# twofold

English | [中文](README.md)

Use one wallpaper for the macOS **desktop** and a different one for the **lock screen**.

## Why

Since macOS Sonoma, the lock screen simply shows the desktop wallpaper, and System Settings has no option for a separate lock-screen picture. The wallpaper store does have a slot that looks like it is for the lock screen (`Idle`), but it is only used by the screen saver; the lock screen never reads it.

So twofold takes a different approach: it stays in the background, **switches the wallpaper to the lock picture when the screen locks, and back to the desktop picture when it unlocks**.

## How it works

- **On lock**: when macOS posts its screen-locked notification, twofold switches to the lock picture.
- **Early switch**: it also switches as soon as the display turns off, the screen saver starts, or the Mac is about to sleep. After closing the lid or an automatic display sleep, the lock screen already shows the right picture when you wake the Mac, so there is no flash.
- **On unlock**: it switches back to the desktop picture. If the Mac wakes without locking, it checks the session about a second later and switches back.
- **New Spaces and displays**: these get the desktop picture too.
- **Image preparation**: `set` uses the built-in `sips` to convert each picture to a JPEG (quality 92) just large enough to fill your biggest screen. Smaller images decode faster, so switches are quicker.

All displays use the same pair of pictures.

## Install

### Homebrew (recommended)

```bash
brew install yousa-mirage/tap/twofold
```

This builds from source; Homebrew takes care of Rust. For the latest code on `main`, use `brew install --HEAD yousa-mirage/tap/twofold`.

### From source

Requires a Rust toolchain. Xcode is not needed.

```bash
cargo install --path .
```

This installs `~/.cargo/bin/twofold`.

## Usage

```bash
# 1. Choose the pictures (either one alone also works; the other stays as it is)
twofold set --desktop ~/Pictures/desk.jpg --lock ~/Pictures/lock.jpg

# 2. Start the background service: runs now and at every login
brew services start twofold   # installed with Homebrew
twofold install               # installed with cargo
```

> [!IMPORTANT]
> If you installed with Homebrew, manage the service with `brew services`: `twofold install` records this version's Cellar path, which stops working after `brew upgrade`, so a Homebrew-installed twofold refuses to run `install`. Use only one of the two, or two processes will swap the wallpaper at once; `twofold status` warns if both are running.

| Command | What it does |
| --- | --- |
| `twofold set -d <image> -l <image>` | Set the desktop picture (`--desktop`) and/or the lock picture (`--lock`); the desktop picture applies right away |
| `twofold status` | Show the current pictures and whether a background service (`twofold install` or `brew services`) is running |
| `twofold off` | Stop using a lock picture; the lock screen shows the desktop picture again |
| `twofold install` | Install and start the background service (a LaunchAgent), for cargo installs |
| `twofold uninstall` | Stop and remove the service set up by `twofold install` |
| `twofold run` | Watch for lock and unlock in the foreground, mainly for debugging; normally launchd runs this after `install` |

While the service is running, pictures changed with `set` take effect without restarting it.

## Files

| What | Where |
| --- | --- |
| Prepared pictures | `~/Library/Application Support/twofold-cli/` |
| Background service (`twofold install`) | `~/Library/LaunchAgents/local.twofold.plist` |
| Background service (`brew services`) | `~/Library/LaunchAgents/homebrew.mxcl.twofold.plist` |
| Log (`twofold install`) | `~/Library/Logs/twofold.log` |
| Log (`brew services`) | `$(brew --prefix)/var/log/twofold.log` |

## Limitations

- **Locking by hand flashes briefly.** With ⌃⌘Q or Lock Screen from the menu, macOS gives no advance notice, so twofold can only switch after the screen has locked, and the desktop picture shows for a moment first. Waking after the lid closes, the display sleeps or the Mac sleeps does not flash.
- **Desktop wallpapers set in System Settings get replaced.** While the service runs, unlocking switches back to the desktop picture twofold has stored. Use `twofold set --desktop` to change the desktop picture.
- **The service has to be running.** Without it nothing switches, and the lock screen shows the desktop picture. Check with `twofold status`.
- Developed and tested on macOS 27 only. It relies on macOS's lock notifications and wallpaper APIs, which a future macOS update could change.

## Uninstall

Installed with Homebrew:

```bash
brew services stop twofold
brew uninstall twofold
```

Installed with cargo:

```bash
twofold uninstall
cargo uninstall twofold-cli
```

Then remove the stored pictures and the log:

```bash
rm -rf ~/Library/Application\ Support/twofold-cli ~/Library/Logs/twofold.log
```

## Development

```bash
just dev      # cargo run
just lint     # cargo clippy --all -- -D warnings
just format   # cargo fmt --all
just build    # cargo build --release
```

Source layout:

| File | Contents |
| --- | --- |
| `src/main.rs` | Command-line entry point (clap) |
| `src/daemon.rs` | Watches lock, unlock, display-sleep and sleep notifications and switches pictures |
| `src/macos.rs` | Sets wallpapers, reads screen sizes and checks the lock state (AppKit / CoreGraphics via objc2) |
| `src/store.rs` | Stores and converts pictures |
| `src/launchd.rs` | Installs and removes the LaunchAgent |

## License

[MIT](LICENSE)
