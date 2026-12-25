# Arch Linux ARM kaynakları

| Kaynak | Kullanım |
|---|---|
| https://archlinuxarm.org/about/downloads | Resmi rootfs ve imza anahtarı `68B3537F…DBE6A6` |
| http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz (+`.sig`) | Taban sistem |
| Arch Linux ARM pacman depoları (rootfs'teki mirrorlist) | Tüm paketler ve güncellemeler |
| https://github.com/archlinuxarm/archlinuxarm-keyring | İmza doğrulama anahtarlığı |
| https://github.com/archlinuxarm/PKGBUILDs | Referans (ör. `core/filesystem`) |

Bu paketler kopyalanmaz veya çatallanmaz. NOVA yalnızca `nova-core` ekler.

## Rootfs üretimi (Ubuntu ana makinede)

    sudo apt install arch-install-scripts qemu-user-static binfmt-support libarchive-tools gnupg curl
    wget http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz{,.sig}
    sudo ./scripts/build-rootfs.sh ArchLinuxARM-aarch64-latest.tar.gz

Çıktı `out/nova-os-aarch64-rootfs.tar.gz` olur. Cihaza, Arch Linux ARM'ın o
cihaz için verdiği kurulum adımlarında resmi arşiv yerine bu dosya kullanılır.
İlk açılışta `pacman-key --init && pacman-key --populate archlinuxarm`
çalıştırın ve varsayılan `root` / `alarm` parolalarını değiştirin.
