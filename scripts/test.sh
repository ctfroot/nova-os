#!/usr/bin/env bash
# Birim testleri ve geçici bir kök dizinde kimlik testi. Sisteme dokunmaz.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --locked
cargo build --locked

bin="${CARGO_TARGET_DIR:-target}/debug/novactl"
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT
mkdir -p "$root/etc" "$root/usr/lib"
printf 'NAME="Arch Linux ARM"\nPRETTY_NAME="Arch Linux ARM"\nID=archarm\n' > "$root/usr/lib/os-release"
cp "$root/usr/lib/os-release" "$root/base.orig"
ln -s ../usr/lib/os-release "$root/etc/os-release"

run() { "$bin" --root "$root" identity "$@"; }

run apply
run apply
[ "$(run status)" = "NOVA OS" ]
cmp "$root/base.orig" "$root/usr/lib/os-release"

# filesystem güncellemesi bağı geri getirirse
ln -sfn ../usr/lib/os-release "$root/etc/os-release"
run apply
[ "$(run status)" = "NOVA OS" ]

run revert
[ "$(readlink "$root/etc/os-release")" = "../usr/lib/os-release" ]
cmp "$root/base.orig" "$root/usr/lib/os-release"

# kullanıcının kendi dosyasına revert dokunmaz
rm "$root/etc/os-release"
echo 'PRETTY_NAME="Ozel"' > "$root/etc/os-release"
run revert
[ "$(run status)" = "Ozel" ]
echo "TÜM TESTLER GEÇTİ"
