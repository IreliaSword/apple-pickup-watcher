//! Dedicated visible Chrome, never the stock/proxy-source session.
use apw_core::purchase::CheckoutMode;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_GUEST: AtomicU64 = AtomicU64::new(0);

fn executable() -> Result<PathBuf, String> {
    let mut candidates = Vec::new();
    if cfg!(target_os = "windows") {
        for name in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
            if let Some(root) = std::env::var_os(name) {
                candidates.push(PathBuf::from(root).join("Google/Chrome/Application/chrome.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        candidates.push(PathBuf::from(
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        ));
    } else {
        candidates
            .extend(["/usr/bin/google-chrome", "/usr/bin/google-chrome-stable"].map(PathBuf::from));
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "未找到 Chrome；不会改用日常浏览器或自动安装。".into())
}

fn arguments(
    profile: &Path,
    mode: CheckoutMode,
    url: &str,
) -> Result<Vec<std::ffi::OsString>, String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "购买入口无效")?;
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("www.apple.com")
        || !parsed.path().starts_with("/jp/shop/")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
    {
        return Err("拒绝非日本 Apple 官网购买入口".into());
    }
    let mut profile_arg = std::ffi::OsString::from("--user-data-dir=");
    profile_arg.push(profile);
    let mut args = vec![profile_arg];
    for flag in [
        "--no-proxy-server",
        "--disable-sync",
        "--no-first-run",
        "--no-default-browser-check",
        "--new-window",
    ] {
        args.push(flag.into());
    }
    if mode == CheckoutMode::Guest {
        args.push("--incognito".into());
    }
    args.push(url.into());
    Ok(args)
}

pub fn open(root: &Path, mode: CheckoutMode, url: &str) -> Result<(), String> {
    let chrome = executable()?;
    let profile = match mode {
        CheckoutMode::Account => root.join("account"),
        CheckoutMode::Guest => {
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            root.join("guest").join(format!(
                "{}-{time}-{}",
                std::process::id(),
                NEXT_GUEST.fetch_add(1, Ordering::Relaxed)
            ))
        }
    };
    let args = arguments(&profile, mode, url)?;
    std::fs::create_dir_all(&profile)
        .map_err(|_| "无法建立专用 Chrome 资料目录；未启动浏览器。")?;
    Command::new(chrome)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Chrome 启动失败；请检查安装和专用资料目录。")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_modes_explicitly_bypass_proxies_without_exposing_debugging_or_secrets() {
        for mode in [CheckoutMode::Account, CheckoutMode::Guest] {
            let args = arguments(
                Path::new("isolated profile"),
                mode,
                "https://www.apple.com/jp/shop/bag",
            )
            .unwrap();
            let args: Vec<_> = args
                .iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect();
            assert!(args.contains(&"--no-proxy-server".into()));
            assert!(args.contains(&"--user-data-dir=isolated profile".into()));
            assert_eq!(
                args.contains(&"--incognito".into()),
                mode == CheckoutMode::Guest
            );
            assert!(
                !args
                    .iter()
                    .any(|s| s.contains("remote-debugging") || s.contains("proxy-server="))
            );
        }
        for url in [
            "http://www.apple.com/jp/shop/bag",
            "https://evil.example/jp/shop/bag",
            "https://www.apple.com/cn/shop/bag",
            "https://a:b@www.apple.com/jp/shop/bag",
            "file:///anything",
        ] {
            assert!(arguments(Path::new("x"), CheckoutMode::Account, url).is_err());
        }
    }
}
