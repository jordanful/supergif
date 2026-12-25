#!/usr/bin/env bash
set -euo pipefail

target=$1
cargo test --locked --target "$target"
cargo build --release --locked --target "$target"
binary="target/$target/release/supergif"
version=$("$binary" --version)
tag="v${version#supergif }"
if [[ ${GITHUB_REF_TYPE:-} == tag && $GITHUB_REF_NAME != "$tag" ]]; then
  echo "Tag must match Cargo.toml ($tag)" >&2
  exit 1
fi

name="supergif-$tag-$target"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name" dist
cp supergif release/INSTALL.md LICENSE "$stage/$name/"
cp "$binary" "$stage/$name/supergif-encoder"
COPYFILE_DISABLE=1 tar -czf "dist/$name.tar.gz" -C "$stage" "$name"

mkdir "$stage/test"
tar -xzf "dist/$name.tar.gz" -C "$stage/test"
cmp LICENSE "$stage/test/$name/LICENSE"
cd "$stage/test/$name"
test "$(./supergif --version)" = "$version"
./supergif --help >/dev/null
dd if=/dev/zero of=input.rgb bs=768 count=2
./supergif-encoder 16 16 20 input.rgb out.gif
test "$(head -c 6 out.gif)" = GIF89a
