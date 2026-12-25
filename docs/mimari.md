# Mimari

    Resmi ALARM rootfs  (imzası doğrulanır)
      + pacman -Syu     (resmi ALARM depoları)
      + nova-core       (ALARM araç zinciriyle makepkg)
      = NOVA OS rootfs

Kaynaklar: [kaynaklar.md](kaynaklar.md)

## Korunanlar (dokunulmaz)
Kernel, bootloader, initramfs, dosya sistemi, ağ yapılandırması, systemd
servisleri, pacman ve depoları, `/usr/lib/os-release`.

## NOVA'nın ekledikleri
| Yol | Görev |
|---|---|
| `/usr/bin/novactl` | info, welcome, identity |
| `/etc/issue.d/nova.issue` | Giriş öncesi ekran (konsol) |
| `/etc/profile.d/nova-welcome.sh` | Giriş sonrası karşılama |
| `/usr/share/libalpm/hooks/nova-identity.hook` | Kimliği güncellemelerden sonra korur |

Tek değiştirilen mevcut dosya `/etc/os-release` bağlantısıdır; yedeği
`/etc/os-release.nova-orig` olarak saklanır.

## Bilinen sınırlar
- `ID=nova` olur. `ID=archarm` değerine bakan üçüncü taraf betikler
  `ID_LIKE` alanını dikkate almıyorsa sistemi tanımayabilir.
- Grafik açılış ekranı (Plymouth) yoktur; initramfs'e dokunmayı gerektirir.
- Rootfs arşivi üretilir; bölümlenmiş SD kart imajı veya ISO üretilmez.

## Lisanslar
NOVA kodu MIT lisanslıdır ve harici Rust bağımlılığı yoktur. Arch Linux ARM
bileşenleri kendi lisanslarıyla, değiştirilmeden kalır.
