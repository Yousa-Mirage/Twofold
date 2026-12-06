# twofold

[English](README-en.md) | 中文

给 macOS 的**桌面**和**锁屏**分别设置不同的壁纸。

## 为什么需要它

从 macOS Sonoma 起，锁屏界面直接显示桌面壁纸，系统设置里没有单独设置锁屏图片的选项。壁纸配置文件中虽然有一个看起来像“锁屏”的槽位（`Idle`），但它只在屏保时使用，锁屏时不会读取。

所以 twofold 换了个思路：在后台常驻，**锁屏时把壁纸换成锁屏图片，解锁后再换回桌面图片**。

## 工作方式

- **锁屏时**：收到系统的锁屏通知后，换成锁屏图片。
- **提前换图**：显示器熄灭、屏保启动、系统准备睡眠时，就先换成锁屏图片。这样合盖、自动息屏后再唤醒，锁屏上已经是锁屏图片。
- **解锁后**：换回桌面图片。如果唤醒后其实没有锁屏，会在约 1 秒后确认并换回。
- **新空间、新显示器**：切换到新的桌面空间或接入显示器时，也会补上桌面图片。
- **图片预处理**：`set` 会用系统自带的 `sips` 把图片转成刚好铺满最大屏幕的 JPEG（质量 92）。图片越小，系统解码越快，切换也越快。

所有显示器使用同一组图片。

## 安装

### Homebrew（推荐）

```bash
brew install yousa-mirage/tap/twofold
```

会从源码编译，Homebrew 会自动准备 Rust。

### 从源码安装

需要 Rust 工具链。

```bash
cargo install --path .
```

程序会安装到 `~/.cargo/bin/twofold`。

## 用法

```bash
# 1. 设置两张图片（可以只给其中一个，另一个保持不变）
twofold set --desktop ~/Pictures/desk.jpg --lock ~/Pictures/lock.jpg

# 2. 启动后台服务：立即运行，之后每次登录自动运行
brew services start twofold   # 用 Homebrew 安装的
twofold install               # 用 cargo 安装的
```

> [!IMPORTANT]
> 用 Homebrew 安装时，请用 `brew services` 管理后台服务：`twofold install` 记录的是当前版本在 Cellar 里的路径，`brew upgrade` 之后就会失效，所以 Homebrew 安装的 twofold 会拒绝执行 `install`。两种方式只能选一种，否则会有两个进程同时切换壁纸；`twofold status` 发现两者同时运行时会提示。

| 命令 | 作用 |
| --- | --- |
| `twofold set -d <图片> -l <图片>` | 设置桌面图片（`--desktop`）和/或锁屏图片（`--lock`），桌面图片会立即生效 |
| `twofold status` | 显示当前图片，以及后台服务（`twofold install` 或 `brew services`）是否在运行 |
| `twofold off` | 停用锁屏图片，锁屏恢复显示桌面图片 |
| `twofold install` | 安装并启动后台服务（LaunchAgent），用于 cargo 安装的版本 |
| `twofold uninstall` | 停止并移除 `twofold install` 安装的后台服务 |
| `twofold run` | 在前台运行监听，主要用于调试 |

后台服务运行期间，用 `set` 换图会直接生效，不需要重启服务。

## 文件位置

| 内容 | 路径 |
| --- | --- |
| 处理后的图片 | `~/Library/Application Support/twofold-cli/` |
| 后台服务配置（`twofold install`） | `~/Library/LaunchAgents/local.twofold.plist` |
| 后台服务配置（`brew services`） | `~/Library/LaunchAgents/homebrew.mxcl.twofold.plist` |
| 日志（`twofold install`） | `~/Library/Logs/twofold.log` |
| 日志（`brew services`） | `$(brew --prefix)/var/log/twofold.log` |

## 已知限制

- **手动锁屏会闪一下。** 按 ⌃⌘Q 或从菜单锁屏时，系统没有提前通知，只能在锁屏之后再换图，所以会先短暂显示桌面图片。合盖、息屏、睡眠后唤醒的情况不会闪。
- **系统设置里换的桌面壁纸会被覆盖。** 后台服务运行时，解锁后会换回 twofold 记录的桌面图片。要换桌面壁纸，请用 `twofold set --desktop`。
- **服务必须在运行。** 没运行时不会切换，锁屏显示的就是桌面图片。用 `twofold status` 可以查看服务状态。

## 卸载

用 Homebrew 安装的：

```bash
brew services stop twofold
brew uninstall twofold
```

用 cargo 安装的：

```bash
twofold uninstall
cargo uninstall twofold-cli
```

最后删除保存的图片和日志：

```bash
rm -rf ~/Library/Application\ Support/twofold-cli ~/Library/Logs/twofold.log
```

## 开发

```bash
just dev      # cargo run
just lint     # cargo clippy --all -- -D warnings
just format   # cargo fmt --all
just build    # cargo build --release
```

源码结构：

| 文件 | 内容 |
| --- | --- |
| `src/main.rs` | 命令行入口（clap） |
| `src/daemon.rs` | 监听锁屏、解锁、息屏、睡眠通知，并切换图片 |
| `src/macos.rs` | 设置壁纸、读取屏幕尺寸、判断是否锁屏（通过 objc2 调用 AppKit / CoreGraphics） |
| `src/store.rs` | 保存和转换图片 |
| `src/launchd.rs` | 安装和移除 LaunchAgent |

## 许可证

[MIT](LICENSE)
