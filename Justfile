set unstable
set lists

[windows]
set shell := ["powershell.exe", "-NoLogo", "-Command"]
[windows]
set script-interpreter := ["powershell.exe", "-NoLogo", "-Command"]

alias b := build
[arg('RELEASE', long='release', short='r', value='--release')]
[arg('VERBOSE', long='verbose', short='v', value='--verbose')]
build RELEASE='' VERBOSE='':
    cargo build --workspace {{ RELEASE }} {{ VERBOSE }}

alias s := start
[arg('LIST', long='list', short='l', value='')]
[arg('RELEASE', long='release', short='r', value='--release')]
start BINARY='engine-service' RELEASE='' LIST='':
    cargo run {{ RELEASE }} --bin {{ if LIST == '' { BINARY } }}

alias l := lint
[env('RUSTFLAGS', '-Dwarnings')]
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features

alias t := test
[arg('ENGINE', long='engine', short='e', value='-p engine-core --lib')]
test ENGINE='':
    cargo test --workspace {{ ENGINE }}
