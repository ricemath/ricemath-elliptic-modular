#!/usr/bin/env bash
# Provision CI here; tools/gate.sh stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/go/bin:$PATH"
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck liboctave-dev libperl-critic-perl libtest2-suite-perl octave perltidy
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 miss_hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
