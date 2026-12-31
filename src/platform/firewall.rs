use std::path::Path;

pub const FIREWALL_RULE_NAME: &str = "HomePod for Windows (Private AirPlay/RAOP UDP)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirewallRuleStatus {
    Installed,
    Missing,
    UnsupportedPlatform,
}

#[cfg(target_os = "windows")]
pub fn rule_status() -> FirewallRuleStatus {
    if check_rule_exists() {
        FirewallRuleStatus::Installed
    } else {
        FirewallRuleStatus::Missing
    }
}

#[cfg(not(target_os = "windows"))]
pub fn rule_status() -> FirewallRuleStatus {
    FirewallRuleStatus::UnsupportedPlatform
}

#[cfg(target_os = "windows")]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub const MDNS_FIREWALL_RULE_NAME: &str = "HomePod for Windows (Private mDNS UDP 5353)";

pub fn build_add_rule_args(exe_path: &Path) -> Result<String, String> {
    let path_str = exe_path
        .to_str()
        .ok_or_else(|| "Executable path is not valid UTF-8".to_string())?;
    if path_str.trim().is_empty()
        || path_str.contains('"')
        || path_str.split(['/', '\\']).any(|seg| seg == "..")
        || path_str.chars().any(|c| {
            c.is_control() || matches!(c, '&' | '|' | ';' | '<' | '>' | '^' | '%' | '$' | '`')
        })
    {
        return Err("Executable path contains unsafe characters.".into());
    }
    Ok(format!(
        "advfirewall firewall add rule name=\"{FIREWALL_RULE_NAME}\" dir=in action=allow program=\"{path_str}\" protocol=UDP profile=private enable=yes"
    ))
}

pub fn build_add_mdns_rule_args() -> String {
    format!(
        "advfirewall firewall add rule name=\"{MDNS_FIREWALL_RULE_NAME}\" dir=in action=allow protocol=UDP localport=5353 profile=private enable=yes"
    )
}

pub fn build_remove_rule_args() -> String {
    format!("advfirewall firewall delete rule name=\"{FIREWALL_RULE_NAME}\"")
}

pub fn build_remove_mdns_rule_args() -> String {
    format!("advfirewall firewall delete rule name=\"{MDNS_FIREWALL_RULE_NAME}\"")
}

#[cfg(target_os = "windows")]
pub fn check_rule_exists() -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("netsh")
        .args([
            "advfirewall",
            "firewall",
            "show",
            "rule",
            &format!("name={FIREWALL_RULE_NAME}"),
        ])
        .creation_flags(CREATE_NO_WINDOW)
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
    let exe =
        std::env::current_exe().map_err(|e| format!("Failed to resolve executable path: {e}"))?;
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

    let verb = to_wide("runas");
    let file = to_wide("netsh.exe");
    let params = to_wide(args);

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
        return Err(
            "Permission prompt was cancelled. You can retry anytime from Windows & Firewall."
                .into(),
        );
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

        let remove = build_remove_rule_args();
        assert!(remove.contains("delete rule"));
        assert!(remove.contains(FIREWALL_RULE_NAME));

        let remove_mdns = build_remove_mdns_rule_args();
        assert!(remove_mdns.contains("delete rule"));
        assert!(remove_mdns.contains(MDNS_FIREWALL_RULE_NAME));

        let evil = PathBuf::from(r#"C:\bad" & calc.exe"#);
        assert!(build_add_rule_args(&evil).is_err());
        assert!(build_add_rule_args(&PathBuf::from(r"C:\Users\%TEMP%\app.exe")).is_err());
        assert!(build_add_rule_args(&PathBuf::from(r"C:\app\..\evil.exe")).is_err());
        assert!(build_add_rule_args(&PathBuf::from("")).is_err());
    }
}
