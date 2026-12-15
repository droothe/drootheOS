#!/usr/bin/env bash
set -e

TARGET="x86_64-unknown-linux-musl"
BUILD_DIR="build"
ROOTFS="$BUILD_DIR/rootfs"
ISO_DIR="$BUILD_DIR/iso"

echo "==> Rust binary'leri derleniyor ($TARGET)..."
cargo build --release --target "$TARGET"

rm -rf "$ROOTFS" "$ISO_DIR" "$BUILD_DIR/drootheos-0.1.0-x86_64.iso"
mkdir -p "$ROOTFS"/{bin,sbin,etc,proc,sys,dev,tmp,root,var/log,var/lib/dpm,usr/local/bin,usr/local/sbin}
mkdir -p "$ISO_DIR/boot/grub"

cp -r rootfs-overlay/* "$ROOTFS/" 2>/dev/null || true

cp "target/$TARGET/release/droothe-init" "$ROOTFS/bin/init"
cp "target/$TARGET/release/droothe-utils" "$ROOTFS/bin/droothe-utils"
[ -f bin-cache/dpm ] && cp bin-cache/dpm "$ROOTFS/bin/dpm"
[ -f bin-cache/sh ] && cp bin-cache/sh "$ROOTFS/bin/sh"

chmod +x "$ROOTFS/bin/"*
chmod +x "$ROOTFS/root/.xinitrc" \
    "$ROOTFS/root/.profile" \
    "$ROOTFS/usr/local/bin/start-gui" \
    "$ROOTFS/usr/local/bin/install-xfce"
chmod 1777 "$ROOTFS/tmp"

echo "==> XFCE paketleri rootfs'e kuruluyor..."
GUEST_RESOLV_BACKUP="$(mktemp)"
cp "$ROOTFS/etc/resolv.conf" "$GUEST_RESOLV_BACKUP"
restore_guest_resolv() {
    cp "$GUEST_RESOLV_BACKUP" "$ROOTFS/etc/resolv.conf"
    rm -f "$GUEST_RESOLV_BACKUP"
}
trap restore_guest_resolv EXIT
cp /etc/resolv.conf "$ROOTFS/etc/resolv.conf"
chroot "$ROOTFS" /bin/sh -c \
    'PATH=/bin:/usr/bin:/usr/local/bin; export PATH; /usr/local/bin/install-xfce'
restore_guest_resolv
trap - EXIT
rm -rf "$ROOTFS/var/cache/dpm/archives"
rm -rf "$ROOTFS/usr/share/man" \
    "$ROOTFS/usr/share/info" \
    "$ROOTFS/usr/share/gtk-doc" \
    "$ROOTFS/usr/include" \
    "$ROOTFS/usr/lib/gcc"
find "$ROOTFS/usr/share/locale" -mindepth 1 -maxdepth 1 -type d \
    ! -name en ! -name en_US ! -name en_GB -exec rm -rf {} +

# Debian's systemd-sysv package replaces the init path used by the kernel.
ln -sfn /bin/init "$ROOTFS/sbin/init"
printf 'Etc/UTC\n' > "$ROOTFS/etc/timezone"
ln -sfn /usr/share/zoneinfo/Etc/UTC "$ROOTFS/etc/localtime"

for cmd in echo pwd ls cat mkdir rm cp uname clear; do
    ln -sf droothe-utils "$ROOTFS/bin/$cmd"
done

echo "==> initramfs.cpio paketleniyor..."
(cd "$ROOTFS" && find . | cpio -H newc -o --quiet > "../iso/boot/initramfs.cpio")

echo "==> Ranix kernel ve GRUB hazırlanıyor..."
cp kernel/ranix.elf "$ISO_DIR/boot/ranix.elf"
cp boot/grub.cfg "$ISO_DIR/boot/grub/grub.cfg"

grub-mkrescue -o "$BUILD_DIR/drootheos-0.1.0-x86_64.iso" "$ISO_DIR"
echo "==> ISO hazır: $BUILD_DIR/drootheos-0.1.0-x86_64.iso"
