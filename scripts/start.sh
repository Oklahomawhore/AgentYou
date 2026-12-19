#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked -p yourself-server
exec ./target/debug/agentyou "$@"
