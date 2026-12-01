use chrono::Utc;
use serde_json::Value;
use snapvault_core::{
    ErrorCode, MediaFormat, MediaItem, MediaVariant, Platform, PostKind, Result, SnapError,
};
use uuid::Uuid;

/// Parsea la salida JSON de `yt-dlp --dump-single-json` (vídeo simple, GIF de X, Reel, carrusel o hilo `entries`).
pub fn parse_ytdlp_json(
    raw_json: &str,
    source_url: &str,
    platform: Platform,
    hinted_kind: PostKind,
) -> Result<Vec<MediaItem>> {
    let start_idx = raw_json.find('{').ok_or_else(|| {
        SnapError::new(
            ErrorCode::ExtractionFailed,
            "yt-dlp no devolvió metadatos JSON válidos.",
            true,
        )
    })?;

    let mut stream =
        serde_json::Deserializer::from_str(&raw_json[start_idx..]).into_iter::<Value>();
    let root: Value = stream
        .next()
        .ok_or_else(|| {
            SnapError::new(
                ErrorCode::ExtractionFailed,
                "yt-dlp devolvió una respuesta JSON vacía.",
                true,
            )
        })?
        .map_err(|e| {
            SnapError::new(
                ErrorCode::ExtractionFailed,
                format!("Error al parsear JSON de yt-dlp: {e}"),
                false,
            )
        })?;

    if let Some(entries) = root.get("entries").and_then(Value::as_array)
        && !entries.is_empty()
    {
        let total = entries.len();
        let kind = if total > 1 && matches!(hinted_kind, PostKind::Single) {
            PostKind::Carousel
        } else {
            hinted_kind
        };
        let mut items = Vec::with_capacity(total);
        for (idx, entry) in entries.iter().enumerate() {
            if let Some(item) =
                parse_single_ytdlp_entry(entry, source_url, platform, kind, idx, total)
            {
                items.push(item);
            }
        }
        if !items.is_empty() {
            return Ok(items);
        }
    }

    parse_single_ytdlp_entry(&root, source_url, platform, hinted_kind, 0, 1)
        .map(|item| vec![item])
        .ok_or_else(|| {
            SnapError::new(
                ErrorCode::ExtractionFailed,
                "No se encontraron pistas multimedia descargables en la publicación.",
                false,
            )
        })
}

fn parse_single_ytdlp_entry(
    v: &Value,
    source_url: &str,
    platform: Platform,
    default_kind: PostKind,
    idx: usize,
    total: usize,
) -> Option<MediaItem> {
    let remote_id = v
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("media")
        .to_string();
    let title = v
        .get("title")
        .or_else(|| v.get("description"))
        .and_then(Value::as_str)
        .map(|s| s.lines().next().unwrap_or(s).trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Publicación multimedia")
        .chars()
        .take(140)
        .collect::<String>();

    let author = v
        .get("uploader_id")
        .or_else(|| v.get("uploader"))
        .or_else(|| v.get("channel"))
        .and_then(Value::as_str)
        .unwrap_or("autor")
        .trim_start_matches('@')
        .to_string();

    let thumbnail_url = v
        .get("thumbnail")
        .and_then(Value::as_str)
        .map(str::to_string);
    let duration_secs = v.get("duration").and_then(Value::as_f64);

    let default_headers = extract_headers(v.get("http_headers"));
    let mut variants = Vec::new();
    let mut best_audio_only_url: Option<String> = None;
    let mut best_audio_abr: f64 = 0.0;
    let mut has_any_audio_track = false;

    if let Some(formats) = v.get("formats").and_then(Value::as_array) {
        for f in formats {
            let acodec = f.get("acodec").and_then(Value::as_str).unwrap_or("none");
            let vcodec = f.get("vcodec").and_then(Value::as_str).unwrap_or("none");
            let f_url = f.get("url").and_then(Value::as_str).unwrap_or_default();
            if f_url.is_empty() || f_url.contains(".m3u8") {
                continue;
            }
            if acodec != "none" {
                has_any_audio_track = true;
            }
            if vcodec == "none" && acodec != "none" {
                let abr = f.get("abr").and_then(Value::as_f64).unwrap_or(64.0);
                if abr >= best_audio_abr {
                    best_audio_abr = abr;
                    best_audio_only_url = Some(f_url.to_string());
                }
            }
        }

        for f in formats {
            let f_url = f.get("url").and_then(Value::as_str).unwrap_or_default();
            if f_url.is_empty() || f_url.contains(".m3u8") {
                continue;
            }
            let ext = f.get("ext").and_then(Value::as_str).unwrap_or("mp4");
            let vcodec = f.get("vcodec").and_then(Value::as_str).unwrap_or("none");
            let acodec = f.get("acodec").and_then(Value::as_str).unwrap_or("none");
            if vcodec == "none" && acodec == "none" {
                continue;
            }

            let media_fmt = map_ext_to_format(ext);
            let width = f.get("width").and_then(Value::as_u64).map(|n| n as u32);
            let height = f.get("height").and_then(Value::as_u64).map(|n| n as u32);
            let tbr = f.get("tbr").and_then(Value::as_f64).map(|n| n as u32);
            let filesize = f
                .get("filesize")
                .or_else(|| f.get("filesize_approx"))
                .and_then(Value::as_u64);
            let format_id = f
                .get("format_id")
                .and_then(Value::as_str)
                .unwrap_or("best")
                .to_string();

            let audio_pair = if vcodec != "none" && acodec == "none" {
                best_audio_only_url.clone()
            } else {
                None
            };

            let res_label = match (width, height) {
                (Some(_), Some(h)) => format!("{h}p"),
                _ if vcodec == "none" => "Solo audio".to_string(),
                _ => "Original".to_string(),
            };
            let label = format!("{} · {}", res_label, media_fmt.extension().to_uppercase());
            let headers = {
                let fh = extract_headers(f.get("http_headers"));
                if fh.is_empty() {
                    default_headers.clone()
                } else {
                    fh
                }
            };

            variants.push(MediaVariant {
                format_id,
                label,
                direct_url: f_url.to_string(),
                audio_url: audio_pair,
                format: media_fmt,
                width,
                height,
                filesize_approx: filesize,
                bitrate_kbps: tbr,
                http_headers: headers,
            });
        }
    }

    if variants.is_empty()
        && let Some(direct_url) = v.get("url").and_then(Value::as_str)
    {
        let ext = v.get("ext").and_then(Value::as_str).unwrap_or("mp4");
        let fmt = map_ext_to_format(ext);
        let width = v.get("width").and_then(Value::as_u64).map(|n| n as u32);
        let height = v.get("height").and_then(Value::as_u64).map(|n| n as u32);
        variants.push(MediaVariant {
            format_id: "default".to_string(),
            label: format!(
                "{} · {}",
                height
                    .map(|h| format!("{h}p"))
                    .unwrap_or_else(|| "Original".to_string()),
                fmt.extension().to_uppercase()
            ),
            direct_url: direct_url.to_string(),
            audio_url: None,
            format: fmt,
            width,
            height,
            filesize_approx: v.get("filesize").and_then(Value::as_u64),
            bitrate_kbps: None,
            http_headers: default_headers,
        });
    }

    if variants.is_empty() {
        return None;
    }

    // Ordenar de mayor a menor calidad (altura -> bitrate) y deduplicar etiquetas idénticas
    variants.sort_by(|a, b| {
        b.height
            .unwrap_or(0)
            .cmp(&a.height.unwrap_or(0))
            .then_with(|| {
                b.bitrate_kbps
                    .unwrap_or(0)
                    .cmp(&a.bitrate_kbps.unwrap_or(0))
            })
    });
    variants.dedup_by(|a, b| a.height == b.height && a.format == b.format);

    // Detectar "GIF" de X (MP4 corto sin pista de audio o procedente de tweet_video_thumb)
    let is_x_gif = platform == Platform::X
        && (!has_any_audio_track
            || variants
                .first()
                .is_some_and(|fv| fv.direct_url.contains("tweet_video")));

    let post_kind = if is_x_gif {
        PostKind::Gif
    } else {
        default_kind
    };

    Some(MediaItem {
        id: Uuid::now_v7(),
        remote_id,
        source_url: source_url.to_string(),
        platform,
        post_kind,
        title,
        author,
        thumbnail_url,
        cached_thumbnail_path: None,
        duration_secs,
        item_index: idx,
        total_items: total,
        is_x_gif,
        variants,
        created_at: Utc::now(),
    })
}

/// Parsea la salida JSON de `gallery-dl -j` (tuplas `[int, url?, metadata]`) para imágenes, carruseles, historias y slideshows.
pub fn parse_gallerydl_json(
    raw_json: &str,
    source_url: &str,
    platform: Platform,
    hinted_kind: PostKind,
) -> Result<Vec<MediaItem>> {
    let arr: Value = serde_json::from_str(raw_json.trim()).map_err(|e| {
        SnapError::new(
            ErrorCode::ExtractionFailed,
            format!("Error al parsear JSON de gallery-dl: {e}"),
            false,
        )
    })?;

    let tuples = arr.as_array().ok_or_else(|| {
        SnapError::new(
            ErrorCode::ExtractionFailed,
            "Formato inesperado de gallery-dl.",
            false,
        )
    })?;

    let mut raw_entries: Vec<(String, &Value)> = Vec::new();
    for entry in tuples {
        if let Some(sub) = entry.as_array() {
            // Código 3 en gallery-dl -j corresponde a una URL directa descargable `[3, "https://...", {meta}]`
            if sub.len() >= 3
                && sub[0].as_i64() == Some(3)
                && let Some(u) = sub[1].as_str()
            {
                raw_entries.push((u.to_string(), &sub[2]));
            }
        }
    }

    if raw_entries.is_empty() {
        return Err(SnapError::new(
            ErrorCode::ExtractionFailed,
            "gallery-dl no encontró archivos multimedia en este enlace.",
            false,
        ));
    }

    let total = raw_entries.len();
    let final_kind = if total > 1 && matches!(hinted_kind, PostKind::Single) {
        if platform == Platform::TikTok {
            PostKind::Slideshow
        } else {
            PostKind::Carousel
        }
    } else {
        hinted_kind
    };

    let mut out = Vec::with_capacity(total);
    for (idx, (direct_url, meta)) in raw_entries.into_iter().enumerate() {
        let ext = meta
            .get("extension")
            .and_then(Value::as_str)
            .unwrap_or_else(|| infer_ext_from_url(&direct_url));
        let fmt = map_ext_to_format(ext);
        let width = meta.get("width").and_then(Value::as_u64).map(|n| n as u32);
        let height = meta.get("height").and_then(Value::as_u64).map(|n| n as u32);

        let remote_id = meta
            .get("tweet_id")
            .or_else(|| meta.get("post_id"))
            .or_else(|| meta.get("media_id"))
            .or_else(|| meta.get("id"))
            .map(|v| match v {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                _ => format!("item_{idx}"),
            })
            .unwrap_or_else(|| format!("item_{idx}"));

        let author = meta
            .get("author")
            .and_then(|a| a.get("name"))
            .or_else(|| meta.get("username"))
            .or_else(|| meta.get("user").and_then(|u| u.get("name")))
            .and_then(Value::as_str)
            .unwrap_or("autor")
            .trim_start_matches('@')
            .to_string();

        let title = meta
            .get("content")
            .or_else(|| meta.get("description"))
            .or_else(|| meta.get("title"))
            .and_then(Value::as_str)
            .map(|s| s.lines().next().unwrap_or(s).trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("Elemento multimedia")
            .chars()
            .take(140)
            .collect::<String>();

        let is_x_gif = platform == Platform::X
            && (meta.get("type").and_then(Value::as_str) == Some("animated_gif")
                || direct_url.contains("tweet_video"));

        let label = match (width, height) {
            (Some(w), Some(h)) => format!("{w}×{h} · {}", fmt.extension().to_uppercase()),
            _ => format!("Original · {}", fmt.extension().to_uppercase()),
        };

        let thumb = if matches!(fmt, MediaFormat::Jpg | MediaFormat::Png | MediaFormat::Webp) {
            Some(direct_url.clone())
        } else {
            meta.get("thumbnail")
                .and_then(Value::as_str)
                .map(str::to_string)
        };

        out.push(MediaItem {
            id: Uuid::now_v7(),
            remote_id,
            source_url: source_url.to_string(),
            platform,
            post_kind: if is_x_gif { PostKind::Gif } else { final_kind },
            title,
            author,
            thumbnail_url: thumb,
            cached_thumbnail_path: None,
            duration_secs: meta.get("duration").and_then(Value::as_f64),
            item_index: idx,
            total_items: total,
            is_x_gif,
            variants: vec![MediaVariant {
                format_id: "original".to_string(),
                label,
                direct_url,
                audio_url: None,
                format: fmt,
                width,
                height,
                filesize_approx: meta.get("filesize").and_then(Value::as_u64),
                bitrate_kbps: None,
                http_headers: Vec::new(),
            }],
            created_at: Utc::now(),
        });
    }

    Ok(out)
}

fn extract_headers(v: Option<&Value>) -> Vec<(String, String)> {
    let Some(obj) = v.and_then(Value::as_object) else {
        return Vec::new();
    };
    obj.iter()
        .filter_map(|(k, val)| val.as_str().map(|s| (k.clone(), s.to_string())))
        .collect()
}

fn map_ext_to_format(ext: &str) -> MediaFormat {
    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" | "mov" => MediaFormat::Mp4,
        "webm" => MediaFormat::Webm,
        "gif" => MediaFormat::Gif,
        "webp" => MediaFormat::Webp,
        "jpg" | "jpeg" => MediaFormat::Jpg,
        "png" => MediaFormat::Png,
        "mp3" => MediaFormat::Mp3,
        "m4a" | "aac" => MediaFormat::M4a,
        _ => MediaFormat::Mp4,
    }
}

fn infer_ext_from_url(u: &str) -> &str {
    let path = u.split('?').next().unwrap_or(u);
    if path.ends_with(".png") {
        "png"
    } else if path.ends_with(".webp") {
        "webp"
    } else if path.ends_with(".gif") {
        "gif"
    } else if path.ends_with(".mp4") {
        "mp4"
    } else {
        "jpg"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_x_gif_from_ytdlp_and_marks_convertible() {
        let json = r#"{
            "id": "185999000111",
            "title": "GIF en bucle épico",
            "uploader_id": "@rustcean",
            "thumbnail": "https://pbs.twimg.com/tweet_video_thumb/abc.jpg",
            "formats": [
                {
                    "format_id": "mp4-high",
                    "url": "https://video.twimg.com/tweet_video/abc.mp4",
                    "ext": "mp4",
                    "vcodec": "avc1",
                    "acodec": "none",
                    "width": 600,
                    "height": 400
                }
            ]
        }"#;
        let items = parse_ytdlp_json(
            json,
            "https://x.com/rustcean/status/185999000111",
            Platform::X,
            PostKind::Single,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(items.len(), 1);
        assert!(items[0].is_x_gif);
        assert_eq!(items[0].post_kind, PostKind::Gif);
        assert_eq!(items[0].author, "rustcean");
    }

    #[test]
    fn parses_gallerydl_carousel_and_tiktok_slideshow() {
        let json = r#"[
            [2, {"post_id": "998877", "username": "studio_ui", "description": "Slideshow 2026"}],
            [3, "https://cdn.example.com/slide1.webp", {"post_id": "998877", "username": "studio_ui", "description": "Slideshow 2026", "extension": "webp", "width": 1080, "height": 1920}],
            [3, "https://cdn.example.com/slide2.webp", {"post_id": "998877", "username": "studio_ui", "description": "Slideshow 2026", "extension": "webp", "width": 1080, "height": 1920}]
        ]"#;
        let items = parse_gallerydl_json(
            json,
            "https://www.tiktok.com/@studio_ui/photo/998877",
            Platform::TikTok,
            PostKind::Single,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].post_kind, PostKind::Slideshow);
        assert_eq!(items[0].total_items, 2);
        assert_eq!(items[1].item_index, 1);
    }
}
