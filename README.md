# drootheOS

drootheOS, Ranix çekirdeği üzerine kurulu bağımsız bir x86_64 işletim sistemi
dağıtımıdır. Userland araçları Rust ile `x86_64-unknown-linux-musl` hedefi için
statik ikililer olarak derlenir. `droothe-init`, PID 1 olarak temel sanal dosya
sistemlerini bağlamayı dener ve `/bin/sh` kabuğunu çalıştırır.

## Gereksinimler

- Rust ve Cargo
- `x86_64-unknown-linux-musl` Rust hedefi
- `cpio`, `gzip` ve `grub-mkrescue`
- QEMU (`make run` için)
- Ranix çekirdeği ELF dosyası, `kernel/` altında (tercihen `ranix.elf`)

Rust hedefini eklemek için:

```sh
rustup target add x86_64-unknown-linux-musl
```

ISO'yu oluşturmak için:

```sh
make iso
```

Oluşturulan imaj `build/drootheos-0.1.0-x86_64.iso` konumuna yazılır.
QEMU'da başlatmak için:

```sh
make run
```

QEMU'da standart VGA'yı kullanın; çekirdek ve açılış günlükleri seri konsola
da aktarılır:

```sh
qemu-system-x86_64 -machine pc -cdrom build/drootheos-0.1.0-x86_64.iso \
  -m 4G -smp 2 -vga std -display sdl \
  -net nic,model=e1000 -net user -serial stdio
```

`bin-cache/sh` ve `bin-cache/dpm` dosyaları ISO oluşturmak için gereklidir.
ISO derlemesi internet bağlantısıyla XFCE paketlerini rootfs'e kurar; bu yüzden
`make iso` sırasında Bash, `chroot` ve root yetkisi gerekir. Çekirdek ve
önbelleğe alınmış ikililer depoya eklenmez.

XFCE4 ve Xorg paketleri ISO'ya önceden kurulur ve açılışta otomatik başlatılır.
GRUB'daki ikinci, metin modu seçeneği GUI autostart'ını kapatıp kurtarma
kabuğunu açar. Grafik oturumu başlayamazsa giriş kabuğu `start-gui` denemesinden
sonra kullanılabilir kalır. `start-gui`, sistem D-Bus'ı ve `XDG_RUNTIME_DIR` ortamını hazırlar, ardından
`startxfce4` çalıştırır. Xorg, Ranix'in `/dev/fb0` basit framebuffer aygıtını
kullanır; 3D hızlandırma veya DRM aygıtı gerekmez. Init ayrıca `devpts`, X11
soket dizini, paylaşımlı bellek ve girdi/TTY aygıt izinlerini hazırlar.
`/tmp` veya `/dev/shm` için tmpfs bağlama desteklenmiyorsa init bu dizinleri
normal dizin olarak hazırlayıp 1777 izinleriyle devam eder. `make run`, QEMU'da
VirtIO grafik, klavye ve tablet aygıtları kullanır ve açılış günlüklerini seri
konsola aktarır.
