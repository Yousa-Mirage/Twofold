//! `twofold install` / `uninstall`: a per-user LaunchAgent that runs `twofold run`
//! at login and restarts it if it exits.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::macos;

const LABEL: &str = "local.twofold";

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

pub fn is_loaded() -> bool {
    Command::new("/bin/launchctl")
        .args(["print", &format!("{}/{LABEL}", domain())])
        .output()
        .is_ok_and(|o| o.status.success())
}

pub fn describe() -> String {
    if is_loaded() {
        format!("运行中（{}）", plist_path().display())
    } else if plist_path().exists() {
        "已安装但未运行".into()
    } else {
        "未安装".into()
    }
}

pub fn install() -> Result<(), String> {
    let exe = std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .map_err(|e| format!("找不到自身路径：{e}"))?;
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

    if is_loaded() {
        bootout();
    }
    launchctl(&["bootstrap", &domain(), &path.to_string_lossy()])?;
    println!("已安装并启动后台服务：{}", path.display());
    println!("它会在每次登录后自动运行。日志：{}", log_path().display());
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    if is_loaded() {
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
