//! Lightweight CLI flag parser for headless daemon and auto-connect usage.
//!
//! Supported flags:
//! - `--connect <HOST[:PORT]>` : connect immediately to a speaker IP/hostname (default port 7000)
//! - `--daemon`                : run without opening the main window (tray/headless mode)
//! - `--help` / `-h`           : print usage text

/// Parsed command-line options.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliOptions {
    pub connect: Option<(String, u16)>,
    pub daemon: bool,
    pub show_help: bool,
}

impl CliOptions {
    pub fn parse<I, S>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut opts = Self::default();
        let mut iter = args.into_iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_ref() {
                "--daemon" => opts.daemon = true,
                "--help" | "-h" => opts.show_help = true,
                "--connect" => {
                    let target = iter
                        .next()
                        .ok_or_else(|| "missing value after --connect".to_string())?;
                    opts.connect = Some(parse_host_port(target.as_ref())?);
                }
                other => return Err(format!("unknown argument: {other}")),
            }
        }
        Ok(opts)
    }
}

fn parse_host_port(s: &str) -> Result<(String, u16), String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err("empty --connect address".to_string());
    }
    if let Some((host, port_str)) = trimmed.rsplit_once(':') {
        if host.is_empty() {
            return Err("empty host in --connect address".to_string());
        }
        let port: u16 = port_str
            .parse()
            .map_err(|_| format!("invalid port in --connect: {port_str}"))?;
        if port == 0 {
            return Err("port must be between 1 and 65535".to_string());
        }
        Ok((host.to_string(), port))
    } else {
        Ok((trimmed.to_string(), 7000))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_daemon_and_connect_flags() {
        let opts = CliOptions::parse(["app", "--daemon", "--connect", "192.168.1.50:5000"])
            .expect("parse ok");
        assert!(opts.daemon);
        assert_eq!(opts.connect, Some(("192.168.1.50".to_string(), 5000)));
    }

    #[test]
    fn defaults_port_to_7000() {
        let opts = CliOptions::parse(["app", "--connect", "192.168.1.50"]).expect("parse ok");
        assert_eq!(opts.connect, Some(("192.168.1.50".to_string(), 7000)));
    }
}
