#!/usr/bin/env bash
set -euo pipefail

build_tools="$(mktemp -d)"
trap 'rm -rf -- "$build_tools"' EXIT
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v rustup >/dev/null; then
  installer="$build_tools/rustup-init.sh"
  curl --proto '=https' --tlsv1.2 --fail --silent --show-error https://sh.rustup.rs -o "$installer"
  sh "$installer" -y --profile minimal --default-toolchain stable --no-modify-path
elif ! rustc +stable --version >/dev/null 2>&1; then
  rustup toolchain install stable --profile minimal
fi
curl -fsSL --retry 3 https://registry.npmjs.org/@deno/linux-x64-glibc/-/linux-x64-glibc-2.5.6.tgz -o "$build_tools/deno.tgz"
expected='aYct9Vp1RgKR2yW9hyWGTIL0EN0MgqaBuD0fbnQHygd4ftSfd/aWcBB3+n7OTUX/YNWSxYkOMLV1N8RWUCj4jw=='
[[ "$(openssl dgst -sha512 -binary "$build_tools/deno.tgz" | openssl base64 -A)" == "$expected" ]]
tar -xzf "$build_tools/deno.tgz" -C "$build_tools" package/deno
deno="$build_tools/package/deno"
"$deno" install --frozen --node-modules-dir=auto
cargo +stable run --quiet --locked --bin package-site
