//! Bóveda de cookies cifrada localmente con **Windows DPAPI** (`CryptProtectData` / `CryptUnprotectData`).
//!
//! Este módulo contiene el ÚNICO bloque `unsafe` permitido en todo el proyecto,
//! estrictamente acotado al FFI oficial de `Crypt32.dll` en Windows 11.

use std::path::{Path, PathBuf};

use snapvault_core::{CookieVault, ErrorCode, Result, SnapError};

#[derive(Debug, Clone)]
pub struct DpapiCookieVault {
    encrypted_file: PathBuf,
}

impl DpapiCookieVault {
    pub fn new(secrets_dir: &Path) -> Self {
        Self {
            encrypted_file: secrets_dir.join("cookies.dpapi.bin"),
        }
    }

    /// Materializa temporalmente `cookies.txt` en un archivo efímero exclusivo para pasar a `yt-dlp`/`gallery-dl`
    /// y devuelve un guardián RAII que sobreescribe con ceros y borra el archivo al salir de ámbito.
    pub fn materialize_ephemeral(&self, temp_dir: &Path) -> Result<Option<EphemeralCookieFile>> {
        let Some(plain) = self.load_cookies()? else {
            return Ok(None);
        };
        let file_path = temp_dir.join(format!("sv_cookies_{}.tmp", uuid::Uuid::now_v7()));
        std::fs::write(&file_path, &plain).map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("No se pudo escribir archivo temporal de cookies: {e}"),
                false,
            )
        })?;
        Ok(Some(EphemeralCookieFile {
            len: plain.len(),
            path: file_path,
        }))
    }
}

pub struct EphemeralCookieFile {
    path: PathBuf,
    len: usize,
}

impl EphemeralCookieFile {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for EphemeralCookieFile {
    fn drop(&mut self) {
        if self.path.exists() {
            let zeros = vec![0u8; self.len.min(65_536)];
            let _ = std::fs::write(&self.path, &zeros);
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

impl CookieVault for DpapiCookieVault {
    fn store_cookies(&self, plaintext_cookies_txt: &[u8]) -> Result<()> {
        let encrypted = dpapi_protect(plaintext_cookies_txt)?;
        std::fs::write(&self.encrypted_file, encrypted).map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("No se pudo guardar la bóveda cifrada de cookies: {e}"),
                false,
            )
        })
    }

    fn load_cookies(&self) -> Result<Option<Vec<u8>>> {
        if !self.encrypted_file.exists() {
            return Ok(None);
        }
        let ciphertext = std::fs::read(&self.encrypted_file).map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("No se pudo leer la bóveda de cookies: {e}"),
                false,
            )
        })?;
        let plain = dpapi_unprotect(&ciphertext)?;
        Ok(Some(plain))
    }

    fn clear_cookies(&self) -> Result<()> {
        if self.encrypted_file.exists() {
            std::fs::remove_file(&self.encrypted_file).map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("No se pudo eliminar la bóveda de cookies: {e}"),
                    false,
                )
            })?;
        }
        Ok(())
    }

    fn has_stored_cookies(&self) -> bool {
        self.encrypted_file.exists()
    }
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn dpapi_protect(plaintext: &[u8]) -> Result<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
    };

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(plaintext.len()).map_err(|_| {
            SnapError::new(
                ErrorCode::EncryptionError,
                "Archivo de cookies demasiado grande.",
                false,
            )
        })?,
        pbData: plaintext.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };

    // SAFETY: `in_blob` apunta a memoria válida de solo lectura durante toda la llamada síncrona a
    // `CryptProtectData`. Si tiene éxito (!= 0), Windows asigna `out_blob.pbData` con `LocalAlloc`,
    // copiamos exactamente `out_blob.cbData` bytes y liberamos el búfer inmediatamente con `LocalFree`.
    unsafe {
        let ok = CryptProtectData(
            &in_blob,
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok == 0 || out_blob.pbData.is_null() {
            return Err(SnapError::new(
                ErrorCode::EncryptionError,
                "Fallo al cifrar cookies con Windows DPAPI.",
                false,
            ));
        }
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let result = slice.to_vec();
        LocalFree(out_blob.pbData as *mut core::ffi::c_void);
        Ok(result)
    }
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn dpapi_unprotect(ciphertext: &[u8]) -> Result<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
    };

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(ciphertext.len()).map_err(|_| {
            SnapError::new(
                ErrorCode::EncryptionError,
                "Datos cifrados inválidos.",
                false,
            )
        })?,
        pbData: ciphertext.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };

    // SAFETY: `in_blob` referencia `ciphertext` válido durante la llamada. `out_blob.pbData` es asignado
    // por `Crypt32.dll` y liberado de forma determinista con `LocalFree` tras copiar los bytes descifrados.
    unsafe {
        let ok = CryptUnprotectData(
            &in_blob,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok == 0 || out_blob.pbData.is_null() {
            return Err(SnapError::new(
                ErrorCode::EncryptionError,
                "No se pudieron descifrar las cookies con Windows DPAPI (¿usuario distinto o archivo corrupto?).",
                false,
            ));
        }
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let result = slice.to_vec();
        std::ptr::write_bytes(out_blob.pbData, 0, out_blob.cbData as usize);
        LocalFree(out_blob.pbData as *mut core::ffi::c_void);
        Ok(result)
    }
}

#[cfg(not(target_os = "windows"))]
fn dpapi_protect(plaintext: &[u8]) -> Result<Vec<u8>> {
    Ok(plaintext.to_vec())
}

#[cfg(not(target_os = "windows"))]
fn dpapi_unprotect(ciphertext: &[u8]) -> Result<Vec<u8>> {
    Ok(ciphertext.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_cookies_through_windows_dpapi() {
        let tmp = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(".cache_test_dpapi");
        let _ = std::fs::create_dir_all(&tmp);
        let vault = DpapiCookieVault::new(&tmp);
        let sample = b"# Netscape HTTP Cookie File\n.x.com\tTRUE\t/\tTRUE\t1999999999\tauth_token\tsecret123\n";

        vault
            .store_cookies(sample)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(vault.has_stored_cookies());

        let raw_on_disk = std::fs::read(&vault.encrypted_file).unwrap_or_else(|e| panic!("{e}"));
        assert_ne!(
            raw_on_disk, sample,
            "El archivo en disco debe estar cifrado con DPAPI"
        );

        let decrypted = vault
            .load_cookies()
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_default();
        assert_eq!(decrypted, sample);

        vault.clear_cookies().unwrap_or_else(|e| panic!("{e}"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
