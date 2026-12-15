.PHONY: iso run clean

iso:
	bash scripts/build-iso.sh

run: iso
	"/mnt/c/Program Files/qemu/qemu-system-x86_64.exe" -machine pc,accel=whpx -cdrom build/drootheos-0.1.0-x86_64.iso -m 4G -smp 2 -vga std -display sdl -net nic,model=e1000 -net user -serial stdio

clean:
	rm -rf build target
