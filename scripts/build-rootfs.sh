#!/usr/bin/env bash
# Resmi Arch Linux ARM AArch64 rootfs'inden NOVA OS rootfs arşivi üretir.
# Derleme ana makinesi (ör. Ubuntu) yalnızca araç sağlar; çıktıya dosyası girmez.
#
# Kullanım: sudo ./scripts/build-rootfs.sh <ArchLinuxARM-aarch64-latest.tar.gz>
# Aynı klasörde .sig dosyası bulunmalıdır.
set -euo pipefail

# https://archlinuxarm.org/about/downloads
KEY=68B3537F39A313B3E574D06777193F152BDBE6A6
KEYRING_URL=https://raw.githubusercontent.com/archlinuxarm/archlinuxarm-keyring/master/archlinuxarm.gpg

die() { echo "Hata: $*" >&2; exit 1; }

[ "$#" -eq 1 ] || die "kullanım: $0 <rootfs.tar.gz>"
[ "$EUID" -eq 0 ] || die "root olarak çalıştırın (sudo)"
for tool in arch-chroot bsdtar gpg curl; do
    command -v "$tool" >/dev/null || die "$tool bulunamadı"
done
[ "$(uname -m)" = aarch64 ] || [ -e /proc/sys/fs/binfmt_misc/qemu-aarch64 ] ||
    die "qemu-aarch64 binfmt etkin değil (qemu-user-static)"

tarball="$(realpath "$1")"
repo="$(realpath "$(dirname "$0")/..")"
out="$repo/out/nova-os-aarch64-rootfs.tar.gz"
work="$(mktemp -d /var/tmp/nova.XXXXXX)"
image="$work/image"
builder="$work/builder"

cleanup() {
    for dir in "$image" "$builder"; do
        if mountpoint -q "$dir"; then
            # Bağlama çözülemezse hiçbir şey silinmez.
            umount -R "$dir" || { echo "Uyarı: $work elle temizlenmeli" >&2; return; }
        fi
    done
    rm -rf --one-file-system "$work"
}
trap cleanup EXIT

echo "==> İmza doğrulanıyor"
export GNUPGHOME="$work/gnupg"
mkdir -m700 "$GNUPGHOME"
curl -fsSL "$KEYRING_URL" | gpg --quiet --import
gpg --status-fd 1 --verify "$tarball.sig" "$tarball" |
    grep -Eq "^\[GNUPG:\] VALIDSIG .*$KEY\$" || die "imza doğrulanamadı"
gpgconf --kill all

# pacman, chroot kökünün bir bağlama noktası olmasını ister.
prepare() {
    mkdir "$1"
    mount --bind "$1" "$1"
}
# qemu altında pacman sandbox'ı çalışmayabildiği için kapatılır.
pac() {
    local root="$1"
    shift
    arch-chroot "$root" pacman --noconfirm --disable-sandbox "$@"
}

echo "==> Arch Linux ARM açılıyor ve güncelleniyor"
prepare "$image"
bsdtar -xpf "$tarball" -C "$image"
arch-chroot "$image" pacman-key --init
arch-chroot "$image" pacman-key --populate archlinuxarm
pac "$image" -Syu

echo "==> nova-core ayrı bir derleme kopyasında derleniyor"
prepare "$builder"
cp -a "$image/." "$builder/"
pac "$builder" -S --needed base-devel rust
mkdir "$builder/home/alarm/nova-os"
cp -a "$repo"/{Cargo.toml,Cargo.lock,LICENSE,src,configs,packages} "$builder/home/alarm/nova-os/"
arch-chroot "$builder" chown -R alarm:alarm /home/alarm/nova-os
# $HOME chroot içindeki kabukta genişlemeli.
# shellcheck disable=SC2016
arch-chroot "$builder" runuser -u alarm -- bash -c \
    'export HOME=/home/alarm; cd ~/nova-os/packages/nova-core && PKGDEST=$HOME/out makepkg'

echo "==> nova-core imaja kuruluyor"
cp "$builder"/home/alarm/out/nova-core-*.pkg.tar.* "$image/root/"
arch-chroot "$image" bash -c 'pacman --noconfirm --disable-sandbox -U /root/nova-core-*.pkg.tar.*'
arch-chroot "$image" novactl identity status | grep -qx "NOVA OS" || die "kimlik uygulanmadı"

# Her cihaz kendi pacman anahtarını üretmeli; ortak gizli anahtar dağıtılmaz.
arch-chroot "$image" gpgconf --homedir /etc/pacman.d/gnupg --kill all
rm -rf "$image/etc/pacman.d/gnupg"
rm -f "$image"/root/nova-core-* "$image"/var/cache/pacman/pkg/*

echo "==> Arşivleniyor"
mkdir -p "$repo/out"
bsdtar --xattrs -czpf "$out" -C "$image" .
echo "Hazır: $out"
