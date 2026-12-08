#![no_std]
#![no_main]

mod console;
mod sbi;
mod lang_items;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));

fn clear_bss() {
    unsafe extern "C" {
        safe fn sbss();
        safe fn ebss();
    }

    unsafe {
        let start = sbss as *const () as usize;
        let end = ebss as *const () as usize;

        core::slice::from_raw_parts_mut(
            start as *mut u8,
            end - start,
        ).fill(0);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main(
    hart_id: usize,
    _dtb_pa: usize,
) -> ! {
    clear_bss();

    println!("[kernel] Boot successful!");
    println!("[kernel] Hello, world!");
    println!("[kernel] Hart ID: {}", hart_id);
    println!("[kernel] Shutting down...");

    sbi::shutdown(false);
}