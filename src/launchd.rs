//! `twofold install` / `uninstall`: a per-user LaunchAgent that runs `twofold run`
//! at login and restarts it if it exits.
//!
//! Homebrew installs run the same `twofold run` through `brew services`
//! instead, under Homebrew's own label; status checks recognise both.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::macos;

const LABEL: &str = "local.twofold";
/// The label `brew services` gives the Homebrew formula's service.
const BREW_LABEL: &str = "homebrew.mxcl.twofold";

unsafe extern "C" {
    fn getuid() -> u32;
}

fn domain() -> String {
    // SAFETY: getuid cannot fail.
    format!("gui/{}", unsafe { getuid() })
}

fn agents_dir() -> PathBuf {
    macos::home_dir().join("Library/LaunchAgents")
}

fn plist_path() -> PathBuf {
    agents_dir().join(format!("{LABEL}.plist"))
}

fn log_path() -> PathBuf {
    macos::home_dir().join("Library/Logs/twofold.log")
}

fn is_loaded(label: &str) -> bool {
    Command::new("/bin/launchctl")
        .args(["print", &format!("{}/{label}", domain())])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Whether a background service is running, from either `twofold install`
/// or `brew services`.
pub fn is_running() -> bool {
    is_loaded(LABEL) || is_loaded(BREW_LABEL)
}

pub fn describe() -> String {
    match (is_loaded(LABEL), is_loaded(BREW_LABEL)) {
        (true, true) => "twofold install 和 brew services 的服务都在运行，会重复切换；\
                         请停掉其中一个"
            .into(),
        (true, false) => format!("运行中（twofold install：{}）", plist_path().display()),
        (false, true) => "运行中（brew services）".into(),
        (false, false) if plist_path().exists() => "已安装但未运行（twofold install）".into(),
        (false, false) => "未运行".into(),
    }
}

/// How to start the service for this copy of twofold.
pub fn start_hint() -> &'static str {
    if installed_by_homebrew() {
        "brew services start twofold"
    } else {
        "twofold install"
    }
}

/// Homebrew keeps formulae under `<prefix>/Cellar/<name>/<version>/`.
fn installed_by_homebrew() -> bool {
    current_exe().is_ok_and(|exe| exe.components().any(|c| c.as_os_str() == "Cellar"))
}

fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .map_err(|e| format!("找不到自身路径：{e}"))
}

pub fn install() -> Result<(), String> {
    if is_loaded(BREW_LABEL) {
        return Err("后台服务已经由 brew services 运行，不需要再 twofold install。".into());
    }
    if installed_by_homebrew() {
        // The Cellar path is versioned, so the agent would break on `brew upgrade`.
        return Err("这是 Homebrew 安装的 twofold，请改用 `brew services start twofold`。".into());
    }
    let exe = current_exe()?;
    if exe.components().any(|c| c.as_os_str() == "target") {
        eprintln!("提示：正在用 target/ 里的程序安装；建议先 `cargo install --path .`，");
        eprintln!("      再用 ~/.cargo/bin/twofold install，这样重新编译或清理不会影响后台服务。");
    }

    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe}</string>
    <string>run</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ProcessType</key><string>Interactive</string>
  <key>StandardErrorPath</key><string>{log}</string>
</dict>
</plist>
"#,
        exe = xml_escape(&exe.to_string_lossy()),
        log = xml_escape(&log_path().to_string_lossy()),
    );

    let path = plist_path();
    fs::create_dir_all(agents_dir())
        .map_err(|e| format!("无法创建 {}：{e}", agents_dir().display()))?;
    fs::write(&path, plist).map_err(|e| format!("无法写入 {}：{e}", path.display()))?;

    if is_loaded(LABEL) {
        bootout();
    }
    launchctl(&["bootstrap", &domain(), &path.to_string_lossy()])?;
    println!("已安装并启动后台服务：{}", path.display());
    println!("它会在每次登录后自动运行。日志：{}", log_path().display());
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    if is_loaded(LABEL) {
        bootout();
    }
    let path = plist_path();
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("无法删除 {}：{e}", path.display()))?;
    }
    println!("已停止并移除后台服务。");
    Ok(())
}

fn bootout() {
    let _ = launchctl(&["bootout", &format!("{}/{LABEL}", domain())]);
}

fn launchctl(args: &[&str]) -> Result<(), String> {
    let out = Command::new("/bin/launchctl")
        .args(args)
        .output()
        .map_err(|e| format!("无法运行 launchctl：{e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "launchctl {} 失败：{}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
