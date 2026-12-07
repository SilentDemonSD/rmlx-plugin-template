# Recipes run under sh (Git Bash on Windows).

default:
    @just --list

# What CI runs: format, lints, the wasm build and the test on the mock host
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo build --release --target wasm32-wasip2
    cargo test

# Build the release files into dist/: <name>.wasm, <name>.plugin.toml and SHA256SUMS
dist:
    #!/usr/bin/env sh
    set -eu
    name=$(sed -n 's/^name = "\(.*\)"/\1/p' plugin.toml | head -n 1)
    cargo build --release --target wasm32-wasip2
    rm -rf dist && mkdir dist
    cp "${CARGO_TARGET_DIR:-target}/wasm32-wasip2/release/$name.wasm" dist/
    cp plugin.toml "dist/$name.plugin.toml"
    cd dist && sha256sum "$name.wasm" "$name.plugin.toml" > SHA256SUMS

# Publish the release as the tag v<version>; by hand until the repository is public and Actions runs
release: dist
    #!/usr/bin/env sh
    set -eu
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' plugin.toml)
    gh release create "v$version" dist/* --title "v$version" --notes "v$version"
