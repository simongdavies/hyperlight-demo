# Default recipe — build everything and run
default: run

# Build the guest binary (requires cargo-hyperlight)
build-guest profile="":
    cd guest && cargo hyperlight build {{ if profile == "release" { "--release" } else { "" } }}

# Build the host binary
build-host profile="":
    cd host && cargo build {{ if profile == "release" { "--release" } else { "" } }}

# Build everything and copy guest binary next to host binary
build profile="": (build-guest profile) (build-host profile)
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "{{ profile }}" = "release" ]; then
        p="release"
    else
        p="debug"
    fi
    cp guest/target/x86_64-hyperlight-none/$p/hyperlight-demo-guest host/target/$p/

# Run the demo (builds everything first, use `just run release` for release mode)
run profile="": (build profile)
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "{{ profile }}" = "release" ]; then
        host/target/release/hyperlight-demo-host
    else
        host/target/debug/hyperlight-demo-host
    fi

# Format all code
fmt:
    cargo fmt --manifest-path host/Cargo.toml
    cargo fmt --manifest-path guest/Cargo.toml

# Lint the host (guest requires special cargo-hyperlight tooling)
lint:
    cargo clippy --manifest-path host/Cargo.toml -- -D warnings

# Clean build artefacts
clean:
    cargo clean --manifest-path host/Cargo.toml
    cargo clean --manifest-path guest/Cargo.toml
