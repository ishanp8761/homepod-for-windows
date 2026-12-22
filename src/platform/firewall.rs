use std::path::Path;

pub const FIREWALL_RULE_NAME: &str = "HomePod for Windows (Private AirPlay/RAOP UDP)";

pub fn build_add_rule_args(exe_path: &Path) -> Result<String, String> {
    let path_str = exe_path
        .to_str()
        .ok_or_else(|| "Executable path is not valid UTF-8".to_string())?;
    if path_str.contains('"') || path_str.chars().any(|c| c.is_control()) {
        return Err("Executable path contains unsafe characters.".into());
    }
    Ok(format!(
        "advfirewall firewall add rule name=\"{FIREWALL_RULE_NAME}\" dir=in action=allow program=\"{path_str}\" protocol=UDP profile=private enable=yes"
    ))
}

pub fn build_remove_rule_args() -> String {
    format!("advfirewall firewall delete rule name=\"{FIREWALL_RULE_NAME}\"")
}

#[cfg(target_os = "windows")]
pub fn check_rule_exists() -> bool {
    use std::process::Command;
    Command::new("netsh")
        .args([
            "advfirewall",
            "firewall",
            "show",
            "rule",
            &format!("name={FIREWALL_RULE_NAME}"),
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
pub fn check_rule_exists() -> bool {
    false
}

#[cfg(target_os = "windows")]
pub fn install_private_firewall_rule_uac() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Failed to resolve executable path: {e}"))?;
    let args = build_add_rule_args(&exe)?;
    run_netsh_elevated(&args)
}

#[cfg(not(target_os = "windows"))]
pub fn install_private_firewall_rule_uac() -> Result<(), String> {
    Err("Windows Firewall configuration is only available on Windows.".into())
}

#[cfg(target_os = "windows")]
pub fn remove_private_firewall_rule_uac() -> Result<(), String> {
    let args = build_remove_rule_args();
    run_netsh_elevated(&args)
}

#[cfg(not(target_os = "windows"))]
pub fn remove_private_firewall_rule_uac() -> Result<(), String> {
    Err("Windows Firewall configuration is only available on Windows.".into())
}

#[cfg(target_os = "windows")]
fn run_netsh_elevated(args: &str) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    let verb: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect();
    let file: Vec<u16> = "netsh.exe"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let params: Vec<u16> = args.encode_utf16().chain(std::iter::once(0)).collect();

    let hinst = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR(params.as_ptr()),
            PCWSTR::null(),
            SW_HIDE,
        )
    };
    if (hinst.0 as isize) <= 32 {
        return Err("UAC elevation was cancelled or failed to launch netsh.exe.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn firewall_args_are_strictly_scoped_and_reject_quotes() {
        let safe = PathBuf::from(r"C:\Program Files\HomePodForWindows\HomePodForWindows.exe");
        let args = build_add_rule_args(&safe).expect("valid path");
        assert!(args.contains("profile=private"));
        assert!(args.contains("protocol=UDP"));
        assert!(args.contains("dir=in"));

        let evil = PathBuf::from(r#"C:\bad" & calc.exe"#);
        assert!(build_add_rule_args(&evil).is_err());
    }
}
