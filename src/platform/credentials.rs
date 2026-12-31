use thiserror::Error;

const CREDENTIAL_PREFIX: &str = "HomePodForWindows:";
#[cfg(target_os = "windows")]
const MAX_CREDENTIAL_BLOB_BYTES: usize = 2560;

#[derive(Debug, Error)]
pub enum CredentialError {
    #[error("invalid credential key")]
    InvalidKey,
    #[error("Windows Credential Manager error: {0}")]
    Platform(String),
    #[error("credential storage is only available on Windows")]
    UnsupportedPlatform,
}

fn target_name(device_id: &str) -> Result<String, CredentialError> {
    let clean = device_id.trim();
    if clean.is_empty() || clean.len() > 128 || clean.chars().any(char::is_control) {
        return Err(CredentialError::InvalidKey);
    }
    Ok(format!("{CREDENTIAL_PREFIX}{clean}"))
}

fn zeroize_bytes(buf: &mut [u8]) {
    for byte in buf.iter_mut() {
        // SAFETY: `byte` is a valid, uniquely borrowed mutable reference.
        unsafe {
            std::ptr::write_volatile(byte, 0);
        }
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

#[cfg(target_os = "windows")]
pub fn store_secret(device_id: &str, secret: &[u8]) -> Result<(), CredentialError> {
    use windows::core::PWSTR;
    use windows::Win32::Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_FLAGS, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    };

    if secret.len() > MAX_CREDENTIAL_BLOB_BYTES {
        return Err(CredentialError::Platform(
            "secret exceeds Windows Credential Manager size limit".into(),
        ));
    }

    let target = target_name(device_id)?;
    let mut target_wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    let mut user_wide: Vec<u16> = "HomePodForWindows"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut blob = secret.to_vec();

    let blob_size = u32::try_from(blob.len())
        .map_err(|_| CredentialError::Platform("credential blob size overflow".into()))?;
    let cred = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_wide.as_mut_ptr()),
        Comment: PWSTR::null(),
        LastWritten: Default::default(),
        CredentialBlobSize: blob_size,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        AttributeCount: 0,
        Attributes: std::ptr::null_mut(),
        TargetAlias: PWSTR::null(),
        UserName: PWSTR(user_wide.as_mut_ptr()),
    };

    let res = unsafe { CredWriteW(&cred, 0) };
    zeroize_bytes(&mut blob);
    res.map_err(|e| CredentialError::Platform(e.to_string()))?;
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn store_secret(device_id: &str, secret: &[u8]) -> Result<(), CredentialError> {
    let _ = target_name(device_id)?;
    let mut copy = secret.to_vec();
    zeroize_bytes(&mut copy);
    Err(CredentialError::UnsupportedPlatform)
}

#[cfg(target_os = "windows")]
pub fn read_secret(device_id: &str) -> Result<Option<Vec<u8>>, CredentialError> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::ERROR_NOT_FOUND;
    use windows::Win32::Security::Credentials::{
        CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
    };

    let target = target_name(device_id)?;
    let target_wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    unsafe {
        if let Err(err) = CredReadW(
            PCWSTR(target_wide.as_ptr()),
            CRED_TYPE_GENERIC,
            0,
            &mut cred_ptr,
        ) {
            if err.code() == ERROR_NOT_FOUND.to_hresult() {
                return Ok(None);
            }
            return Err(CredentialError::Platform(err.to_string()));
        }

        if cred_ptr.is_null() {
            return Ok(None);
        }
        let cred = &*cred_ptr;
        let data = if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize)
                .to_vec()
        };
        CredFree(cred_ptr as *const std::ffi::c_void);
        Ok(Some(data))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read_secret(device_id: &str) -> Result<Option<Vec<u8>>, CredentialError> {
    let _ = target_name(device_id)?;
    Ok(None)
}

#[cfg(target_os = "windows")]
pub fn delete_secret(device_id: &str) -> Result<(), CredentialError> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::ERROR_NOT_FOUND;
    use windows::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};

    let target = target_name(device_id)?;
    let target_wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        if let Err(err) = CredDeleteW(PCWSTR(target_wide.as_ptr()), CRED_TYPE_GENERIC, 0) {
            if err.code() != ERROR_NOT_FOUND.to_hresult() {
                return Err(CredentialError::Platform(err.to_string()));
            }
        }
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn delete_secret(device_id: &str) -> Result<(), CredentialError> {
    let _ = target_name(device_id)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_name_validates_key_bounds_and_control_chars() {
        assert!(target_name("").is_err());
        assert!(target_name("   ").is_err());
        assert!(target_name("bad\nkey").is_err());
        assert!(target_name(&"a".repeat(129)).is_err());
        assert_eq!(
            target_name("AA:BB:CC").unwrap(),
            "HomePodForWindows:AA:BB:CC"
        );
    }
}
