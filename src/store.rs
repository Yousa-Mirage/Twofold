//! Stored pictures: ~/Library/Application Support/twofold-cli/{desktop,lock}-<time>.jpg
//!
//! The newest file of each kind is the current one; the daemon re-reads the
//! folder on every event, so `twofold set` takes effect without a restart.
//! Names are unique per `set` because WallpaperAgent ignores a "change" to
//! the path it already shows.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::macos;

pub fn dir() -> PathBuf {
    macos::home_dir().join("Library/Application Support/twofold-cli")
}

pub fn desktop_image() -> Option<PathBuf> {
    newest("desktop-")
}

pub fn lock_image() -> Option<PathBuf> {
    newest("lock-")
}

fn newest(prefix: &str) -> Option<PathBuf> {
    fs::read_dir(dir())
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(prefix))
        })
        .max()
}

pub fn set(desktop: Option<&Path>, lock: Option<&Path>) -> Result<(), String> {
    if desktop.is_none() && lock.is_none() {
        return Err("请至少给出 --desktop 或 --lock".into());
    }
    let mtm = macos::main_thread()?;
    fs::create_dir_all(dir()).map_err(|e| format!("无法创建 {}：{e}", dir().display()))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("系统时间异常：{e}"))?
        .as_millis();
    let screens = macos::screen_pixel_sizes(mtm);

    if let Some(src) = desktop {
        let dest = dir().join(format!("desktop-{stamp}.jpg"));
        convert(src, &dest, &screens)?;
        remove_others("desktop-", &dest);
        macos::show(&dest, mtm)?;
        println!("桌面图片已设置：{}", src.display());
    }
    if let Some(src) = lock {
        let dest = dir().join(format!("lock-{stamp}.jpg"));
        convert(src, &dest, &screens)?;
        remove_others("lock-", &dest);
        println!("锁屏图片已设置：{}", src.display());
    }
    if desktop_image().is_none() {
        println!("提示：还没有桌面图片，用 --desktop 设置。");
    }
    if !crate::launchd::is_running() {
        println!(
            "提示：后台服务没在运行，锁屏时不会切换。运行 `{}` 启动它。",
            crate::launchd::start_hint()
        );
    }
    Ok(())
}

pub fn off() -> Result<(), String> {
    for path in fs::read_dir(dir())
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
    {
        if path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("lock-"))
        {
            fs::remove_file(&path).map_err(|e| format!("无法删除 {}：{e}", path.display()))?;
        }
    }
    println!("已停用锁屏图片，锁屏会显示桌面图片。");
    Ok(())
}

fn remove_others(prefix: &str, keep: &Path) {
    for path in fs::read_dir(dir())
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
    {
        let ours = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with(prefix));
        if ours && path != keep {
            let _ = fs::remove_file(path);
        }
    }
}

/// Writes a JPEG just large enough to fill the biggest screen, using the
/// system's `sips`. Big PNGs take WallpaperAgent noticeably longer to decode,
/// which lengthens the moment the old picture shows after a lock.
fn convert(src: &Path, dest: &Path, screens: &[(f64, f64)]) -> Result<(), String> {
    if !src.is_file() {
        return Err(format!("找不到图片：{}", src.display()));
    }
    let (w, h) = pixel_size(src)?;
    let fill = screens
        .iter()
        .map(|&(sw, sh)| (sw / w).max(sh / h))
        .fold(0.0_f64, f64::max);
    let mut args: Vec<String> = vec![
        "-s".into(),
        "format".into(),
        "jpeg".into(),
        "-s".into(),
        "formatOptions".into(),
        "92".into(),
    ];
    if fill > 0.0 && fill < 1.0 {
        args.extend(["-Z".into(), ((w.max(h) * fill).ceil() as u64).to_string()]);
    }
    let out = Command::new("/usr/bin/sips")
        .args(&args)
        .arg(src)
        .arg("--out")
        .arg(dest)
        .output()
        .map_err(|e| format!("无法运行 sips：{e}"))?;
    if !out.status.success() || !dest.is_file() {
        return Err(format!(
            "无法转换图片 {}：{}",
            src.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn pixel_size(src: &Path) -> Result<(f64, f64), String> {
    let out = Command::new("/usr/bin/sips")
        .args(["-g", "pixelWidth", "-g", "pixelHeight"])
        .arg(src)
        .output()
        .map_err(|e| format!("无法运行 sips：{e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let value = |key: &str| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix(key)?.trim().parse::<f64>().ok())
    };
    match (value("pixelWidth:"), value("pixelHeight:")) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Ok((w, h)),
        _ => Err(format!("不是可识别的图片：{}", src.display())),
    }
}
