TARGET := riscv64gc-unknown-none-elf
SCHED ?= rr
ifeq ($(SCHED),rr)
SCHED_FLAGS := --no-default-features
else ifeq ($(SCHED),mlfq)
SCHED_FLAGS := --no-default-features --features mlfq
else ifeq ($(SCHED),mlfq-test)
SCHED_FLAGS := --no-default-features --features mlfq-test
else
$(error Invalid SCHED "$(SCHED)". Choose rr, mlfq, or mlfq-test)
endif
KERNEL_TARGET_DIR := target/$(SCHED)
KERNEL_ELF := $(KERNEL_TARGET_DIR)/$(TARGET)/release/os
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
	cargo build --release --locked --target-dir $(KERNEL_TARGET_DIR) $(SCHED_FLAGS)

fs-img:
	$(MAKE) -C ../user build
	cd ../easy-fs-fuse && cargo run --release --locked -- \
		-s ../user/src/bin/ -t ../user/target/$(TARGET)/release/ \
		--init $(INIT) --output $(abspath $(FS_IMG))

run: build
	$(MAKE) boot SCHED=$(SCHED)

boot:
	$(QEMU) $(QEMU_ARGS)

gdbserver: build
	$(QEMU) $(QEMU_ARGS) -s -S

gdbclient:
	gdb-multiarch -ex 'file $(KERNEL_ELF)' -ex 'target remote localhost:1234'

clean:
	cargo clean --target-dir target
