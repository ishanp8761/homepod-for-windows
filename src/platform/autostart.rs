#[cfg(target_os = "windows")]
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(target_os = "windows")]
const VALUE_NAME: &str = "HomePodForWindows";

pub fn format_autostart_command(exe_path: &std::path::Path) -> Result<String, String> {
    let path_str = exe_path
        .to_str()
        .ok_or_else(|| "Executable path is not valid UTF-8.".to_string())?;
    if path_str.trim().is_empty()
        || path_str.contains('"')
        || path_str.split(['/', '\\']).any(|seg| seg == "..")
        || path_str.chars().any(char::is_control)
    {
        return Err("Executable path contains unsafe characters for startup registry.".into());
    }
    Ok(format!("\"{path_str}\" --minimized"))
}

#[cfg(target_os = "windows")]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
pub fn set_start_with_windows(enable: bool) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey_wide = to_wide(RUN_SUBKEY);
    let name_wide = to_wide(VALUE_NAME);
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
            let cmd = format_autostart_command(&exe)?;
            let data_u16 = to_wide(&cmd);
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

    let subkey_wide = to_wide(RUN_SUBKEY);
    let name_wide = to_wide(VALUE_NAME);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn autostart_command_quotes_safe_paths_and_rejects_injection() {
        let ok = format_autostart_command(&PathBuf::from(
            r"C:\Program Files\HomePodForWindows\HomePodForWindows.exe",
        ))
        .expect("safe path");
        assert_eq!(
            ok,
            r#""C:\Program Files\HomePodForWindows\HomePodForWindows.exe" --minimized"#
        );
        assert!(format_autostart_command(&PathBuf::from(r#"C:\bad" & calc.exe"#)).is_err());
        assert!(format_autostart_command(&PathBuf::from(r"C:\app\..\evil.exe")).is_err());
        assert!(format_autostart_command(&PathBuf::from("")).is_err());
    }
}
