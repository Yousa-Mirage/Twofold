//! twofold — separate desktop and lock-screen wallpapers on macOS.
//!
//! macOS draws the lock screen from the desktop wallpaper, so there is no
//! setting for a separate lock-screen picture. `twofold run` stays in the
//! background and swaps the wallpaper when the screen locks (or earlier,
//! when the display sleeps) and back when it unlocks.

mod daemon;
mod launchd;
mod macos;
mod store;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "twofold", version, about = "分别设置 macOS 的桌面和锁屏壁纸")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 设置桌面和/或锁屏图片
    Set {
        /// 桌面图片
        #[arg(long, short)]
        desktop: Option<PathBuf>,
        /// 锁屏图片
        #[arg(long, short)]
        lock: Option<PathBuf>,
    },
    /// 停用锁屏图片：锁屏与桌面恢复为同一张
    Off,
    /// 前台常驻运行，监听锁屏/解锁并切换
    Run,
    /// 安装为登录后自动运行的后台服务并立即启动
    Install,
    /// 停止并移除后台服务
    Uninstall,
    /// 显示当前图片和后台服务状态
    Status,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Set { desktop, lock } => store::set(desktop.as_deref(), lock.as_deref()),
        Command::Off => store::off(),
        Command::Run => daemon::run(),
        Command::Install => launchd::install(),
        Command::Uninstall => launchd::uninstall(),
        Command::Status => status(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("twofold: {e}");
            ExitCode::FAILURE
        }
    }
}

fn status() -> Result<(), String> {
    let show = |p: Option<PathBuf>| p.map_or("（未设置）".into(), |p| p.display().to_string());
    println!("桌面图片：{}", show(store::desktop_image()));
    println!("锁屏图片：{}", show(store::lock_image()));
    println!("后台服务：{}", launchd::describe());
    Ok(())
}
