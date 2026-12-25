#!/usr/bin/env bash
# Arch Linux ARM üzerinde, root OLMAYAN kullanıcıyla çalıştırın.
set -euo pipefail
cd "$(dirname "$0")/../packages/nova-core"
makepkg --syncdeps --force --cleanbuild
