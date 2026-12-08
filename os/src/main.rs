#![no_std]
#![no_main]

extern crate alloc;

macro_rules! linker_symbol_addr {
    ($symbol:path) => {
        ($symbol as *const ()).addr()
    };
}

#[macro_use]
mod console;

mod sbi;
mod lang_items;
mod config;
mod mm;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));

fn clear_bss() {
    unsafe extern "C" {
        safe fn sbss();
        safe fn ebss();
    }

    unsafe {
        let start = linker_symbol_addr!(sbss);
        let end = linker_symbol_addr!(ebss);

        core::ptr::write_bytes(
            start as *mut u8,
            0,
            end - start,
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main(
    hart_id: usize,
    _dtb_pa: usize,
) -> ! {
    clear_bss();

    println!("[kernel] Boot successful!");
    println!("[kernel] Hart ID: {}", hart_id);

    // 初始化内核堆
    mm::init();

    println!("[kernel] Heap initialized!");

    // 测试动态内存分配
    mm::test();

    println!("[kernel] Shutting down...");

    sbi::shutdown(false);
}