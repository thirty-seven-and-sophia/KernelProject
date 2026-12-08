// Source: https://github.com/rcore-os/rCore-Tutorial-v3/blob/47bbec297476f0009b8b3ac99fc9fb11743bd837/os/src/boards/qemu.rs (GPL-3.0).
pub const MEMORY_END: usize = 0x8800_0000;

pub const MMIO: &[(usize, usize)] = &[
    (0x0010_0000, 0x00_2000), // VIRT_TEST/RTC  in virt machine
    (0x1000_1000, 0x00_1000), // Virtio Block in virt machine
];

pub type BlockDeviceImpl = crate::drivers::block::VirtIOBlock;
