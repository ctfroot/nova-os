#!/usr/bin/env bash
# Derlenen paketi kurar. Sistem güncellemesi veya disk işlemi yapmaz.
set -euo pipefail
cd "$(dirname "$0")/../packages/nova-core"

if ! grep -qs '^ID=archarm$' /usr/lib/os-release; then
    echo "Hata: bu sistem Arch Linux ARM değil." >&2
    exit 1
fi

# PKGDEST ayarlı olsa da doğru dosyayı bulur.
mapfile -t packages < <(makepkg --packagelist)
sudo pacman -U "${packages[0]}"
