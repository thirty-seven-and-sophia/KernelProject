TARGET := riscv64gc-unknown-none-elf
KERNEL_ELF := target/$(TARGET)/release/os

QEMU := qemu-system-riscv64
QEMU_ARGS := -machine virt \
             -m 128M \
             -smp 1 \
             -nographic \
             -bios default \
             -kernel $(KERNEL_ELF)

.PHONY: build run clean

build:
	cargo build --release

run: build
	$(QEMU) $(QEMU_ARGS)

clean:
	cargo clean