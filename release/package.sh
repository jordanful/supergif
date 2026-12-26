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
for _ in 1 2; do
  printf 'P6\n16 16\n255\n'
  dd if=/dev/zero bs=768 count=1 status=none
done > input.ppm
printf '# timecode format v2\n0\n50\n' > timestamps.txt
./supergif-encoder --ppm input.ppm --timestamps timestamps.txt out.gif
test "$(head -c 6 out.gif)" = GIF89a
