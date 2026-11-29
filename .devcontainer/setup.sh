#!/usr/bin/env bash
set -e
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf ffmpeg libssl-dev pkg-config
cargo install tauri-cli --version '^2' --locked
cargo install create-tauri-app --locked
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
echo "Pronto! Rode: cargo build -p kairo-core"
