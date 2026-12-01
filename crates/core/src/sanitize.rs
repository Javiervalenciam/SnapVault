use std::net::IpAddr;
use url::Url;

use crate::error::{ErrorCode, Result, SnapError};

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON",
    "PRN",
    "AUX",
    "NUL",
    "COM1",
    "COM2",
    "COM3",
    "COM4",
    "COM5",
    "COM6",
    "COM7",
    "COM8",
    "COM9",
    "LPT1",
    "LPT2",
    "LPT3",
    "LPT4",
    "LPT5",
    "LPT6",
    "LPT7",
    "LPT8",
    "LPT9",
    "COM\u{00b9}",
    "COM\u{00b2}",
    "COM\u{00b3}",
    "LPT\u{00b9}",
    "LPT\u{00b2}",
    "LPT\u{00b3}",
];

const MAX_COMPONENT_CHARS: usize = 180;

/// Saneamiento estricto para nombres de archivo en Windows 11:
/// - Elimina caracteres ilegales `<>:"/\|?*` y caracteres de control `0x00..=0x1F`.
/// - Previene *path traversal* (`..`, separadores de ruta y prefijos UNC).
/// - Recorta espacios y puntos finales prohibidos por Win32.
/// - Neutraliza nombres reservados de dispositivo (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`),
///   incluso seguidos de extensión (`CON.mp4` -> `_CON.mp4`).
pub fn sanitize_windows_filename(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();

    // Colapsar espacios múltiples y recortar espacios/puntos extremos
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches([' ', '.']);

    let base = if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        fallback.trim_matches([' ', '.'])
    } else {
        trimmed
    };

    let base = if base.is_empty() {
        "snapvault_media"
    } else {
        base
    };

    // Truncar por número de valores escalares Unicode sin partir UTF-8
    let truncated: String = base.chars().take(MAX_COMPONENT_CHARS).collect();
    let truncated = truncated.trim_end_matches([' ', '.']).to_string();

    let candidate = if truncated.is_empty() {
        "snapvault_media".to_string()
    } else {
        truncated
    };

    let stem = candidate.split('.').next().unwrap_or(&candidate).trim();

    let is_reserved = WINDOWS_RESERVED_NAMES
        .iter()
        .any(|r| stem.eq_ignore_ascii_case(r));

    if is_reserved {
        format!("_{candidate}")
    } else {
        candidate
    }
}

/// Expande plantillas seguras como `{platform}_{author}_{date}_{title}_{id}.{ext}` saneando cada token.
#[allow(clippy::too_many_arguments)]
pub fn expand_filename_template(
    template: &str,
    platform: &str,
    author: &str,
    date_ymd: &str,
    title: &str,
    remote_id: &str,
    index: Option<usize>,
    extension: &str,
) -> String {
    let safe_tpl = if template.trim().is_empty() {
        "{platform}_{author}_{title}_{id}"
    } else {
        template.trim()
    };

    let expanded = safe_tpl
        .replace("{platform}", &sanitize_windows_filename(platform, "media"))
        .replace("{author}", &sanitize_windows_filename(author, "unknown"))
        .replace("{date}", &sanitize_windows_filename(date_ymd, "00000000"))
        .replace("{title}", &sanitize_windows_filename(title, "post"))
        .replace("{id}", &sanitize_windows_filename(remote_id, "0"));

    let mut stem = sanitize_windows_filename(&expanded, "snapvault_media");
    if let Some(idx) = index {
        stem = format!("{stem}_{:02}", idx + 1);
    }

    let safe_ext = sanitize_windows_filename(extension.trim_start_matches('.'), "mp4");
    format!("{stem}.{safe_ext}")
}

/// Valida que una URL sea `https://` válida y no apunte a direcciones privadas/loopback/link-local (anti-SSRF).
/// `allow_loopback_http` solo se habilita en tests de integración con `wiremock`.
pub fn validate_public_https_url(raw_url: &str, allow_loopback_http: bool) -> Result<Url> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() || trimmed.len() > 4096 {
        return Err(SnapError::invalid_url(
            "La URL está vacía o supera los 4096 caracteres.",
        ));
    }

    let parsed = Url::parse(trimmed)
        .map_err(|e| SnapError::invalid_url(format!("Formato de URL inválido: {e}")))?;

    match parsed.scheme() {
        "https" => {}
        "http" if allow_loopback_http => {}
        other => {
            return Err(SnapError::new(
                ErrorCode::UnsafeUrlScheme,
                format!("Esquema de URL no permitido: '{other}://'"),
                false,
            )
            .with_hint("Por seguridad, SnapVault solo procesa enlaces cifrados con https://."));
        }
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| SnapError::invalid_url("La URL no contiene un dominio válido."))?;

    if !allow_loopback_http {
        if host.eq_ignore_ascii_case("localhost") || host.ends_with(".local") {
            return Err(SnapError::new(
                ErrorCode::UnsafeUrlScheme,
                "Las direcciones locales no están permitidas.",
                false,
            ));
        }

        let bare_host = host.trim_start_matches('[').trim_end_matches(']');
        if let Ok(ip) = bare_host.parse::<IpAddr>() {
            let blocked = match ip {
                IpAddr::V4(v4) => {
                    v4.is_loopback()
                        || v4.is_private()
                        || v4.is_link_local()
                        || v4.is_broadcast()
                        || v4.is_unspecified()
                }
                IpAddr::V6(v6) => {
                    v6.is_loopback()
                        || v6.is_unspecified()
                        || (v6.segments()[0] & 0xfe00) == 0xfc00
                        || (v6.segments()[0] & 0xffc0) == 0xfe80
                }
            };
            if blocked {
                return Err(SnapError::new(
                    ErrorCode::UnsafeUrlScheme,
                    "Direcciones IP privadas o de loopback bloqueadas por seguridad.",
                    false,
                ));
            }
        }
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn blocks_windows_reserved_device_names() {
        assert_eq!(sanitize_windows_filename("CON", "fallback"), "_CON");
        assert_eq!(sanitize_windows_filename("prn.mp4", "fallback"), "_prn.mp4");
        assert_eq!(
            sanitize_windows_filename("LPT1.txt", "fallback"),
            "_LPT1.txt"
        );
        assert_eq!(sanitize_windows_filename("aux", "fallback"), "_aux");
    }

    #[test]
    fn strips_illegal_characters_and_trailing_dots() {
        assert_eq!(
            sanitize_windows_filename("Mi:Vídeo*Increíble?.mp4...", "fb"),
            "Mi_Vídeo_Increíble_.mp4"
        );
        assert_eq!(
            sanitize_windows_filename("..\\..\\Windows\\System32", "fb"),
            "_.._Windows_System32"
        );
        assert_eq!(
            sanitize_windows_filename("   ...   ", "respaldo"),
            "respaldo"
        );
    }

    #[test]
    fn expands_template_cleanly() {
        let name = expand_filename_template(
            "{platform}_{author}_{date}_{id}",
            "x",
            "@creator:1",
            "2026-11-17",
            "Demo",
            "18990011",
            Some(0),
            ".mp4",
        );
        assert_eq!(name, "x_@creator_1_2026-11-17_18990011_01.mp4");
    }

    #[test]
    fn rejects_non_https_and_private_ips() {
        assert!(validate_public_https_url("file:///C:/Windows/win.ini", false).is_err());
        assert!(validate_public_https_url("http://x.com/user/status/1", false).is_err());
        assert!(validate_public_https_url("https://127.0.0.1/video.mp4", false).is_err());
        assert!(validate_public_https_url("https://192.168.1.10/video.mp4", false).is_err());
        assert!(validate_public_https_url("http://127.0.0.1:8080/video.mp4", true).is_ok());
        assert!(validate_public_https_url("https://x.com/user/status/123456", false).is_ok());
    }

    proptest! {
        #[test]
        fn sanitized_names_never_contain_win32_forbidden_chars_or_end_with_dot_space(s in "\\PC{0,300}") {
            let out = sanitize_windows_filename(&s, "fallback");
            prop_assert!(!out.is_empty());
            prop_assert!(out.chars().count() <= MAX_COMPONENT_CHARS + 1);
            prop_assert!(!out.ends_with('.'));
            prop_assert!(!out.ends_with(' '));
            for ch in out.chars() {
                prop_assert!(!ch.is_control());
                prop_assert!(!matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'));
            }
        }
    }
}
