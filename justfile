alias fmt := format
alias check := lint

format:
    cargo fmt --all

lint:
    cargo clippy --all -- -D warnings

dev:
    cargo run

build:
    cargo build --release

install:
    cargo install --path .
    twofold install

uninstall:
    twofold uninstall
    cargo uninstall twofold-cli
    rm -rf ~/Library/Application\ Support/twofold-cli ~/Library/Logs/twofold.log
