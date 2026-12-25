# NOVA OS

Arch Linux ARM üzerine kurulan küçük bir özelleştirme katmanı (`nova-core`).

Arch Linux ARM kurulu bir cihazda, normal kullanıcıyla:

    sudo pacman -S --needed base-devel rust
    ./scripts/test.sh
    ./scripts/build.sh
    ./scripts/install.sh

Kaldırmak (ve eski kimliğe dönmek) için: `sudo pacman -R nova-core`

Hazır NOVA rootfs üretmek için: [docs/kaynaklar.md](docs/kaynaklar.md)

Ayrıntılar: [docs/mimari.md](docs/mimari.md)
