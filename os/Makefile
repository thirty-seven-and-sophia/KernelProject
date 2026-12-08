TARGET := riscv64gc-unknown-none-elf
KERNEL_ELF := target/$(TARGET)/release/os
INIT ?= initproc
FS_IMG := ../user/target/$(TARGET)/release/$(INIT).img
QEMU := qemu-system-riscv64
QEMU_ARGS := -machine virt -m 128M -smp 1 -nographic -bios default \
	-kernel $(KERNEL_ELF) -global virtio-mmio.force-legacy=true \
	-drive file=$(FS_IMG),if=none,format=raw,id=x0 \
	-device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0

.PHONY: build kernel fs-img run boot gdbserver gdbclient clean

build: kernel fs-img

kernel:
	cargo build --release --locked

fs-img:
	$(MAKE) -C ../user build
	cd ../easy-fs-fuse && cargo run --release --locked -- \
		-s ../user/src/bin/ -t ../user/target/$(TARGET)/release/ \
		--init $(INIT) --output $(abspath $(FS_IMG))

run: build boot

boot:
	$(QEMU) $(QEMU_ARGS)

gdbserver: build
	$(QEMU) $(QEMU_ARGS) -s -S

gdbclient:
	gdb-multiarch -ex 'file $(KERNEL_ELF)' -ex 'target remote localhost:1234'

clean:
	cargo clean
