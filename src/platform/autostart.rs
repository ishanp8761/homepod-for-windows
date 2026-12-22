const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "HomePodForWindows";

#[cfg(target_os = "windows")]
pub fn set_start_with_windows(enable: bool) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey_wide: Vec<u16> = RUN_SUBKEY
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let name_wide: Vec<u16> = VALUE_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey = HKEY::default();

    unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_wide.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("Failed to open startup registry key: {e}"))?;

        let result = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Failed to resolve executable path: {e}"))?;
            let quoted = format!("\"{}\" --minimized", exe.display());
            let data_u16: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
            let byte_slice = std::slice::from_raw_parts(
                data_u16.as_ptr() as *const u8,
                data_u16.len() * std::mem::size_of::<u16>(),
            );
            RegSetValueExW(
                hkey,
                PCWSTR(name_wide.as_ptr()),
                0,
                REG_SZ,
                Some(byte_slice),
            )
            .ok()
            .map_err(|e| format!("Failed to write startup registry entry: {e}"))
        } else {
            match RegDeleteValueW(hkey, PCWSTR(name_wide.as_ptr())).ok() {
                Ok(()) => Ok(()),
                Err(e) if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(()),
                Err(e) => Err(format!("Failed to remove startup registry entry: {e}")),
            }
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_start_with_windows(_enable: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn is_start_with_windows_enabled() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
    };

    let subkey_wide: Vec<u16> = RUN_SUBKEY
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let name_wide: Vec<u16> = VALUE_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey = HKEY::default();

    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_wide.as_ptr()),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let exists =
            RegQueryValueExW(hkey, PCWSTR(name_wide.as_ptr()), None, None, None, None).is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_start_with_windows_enabled() -> bool {
    false
}
