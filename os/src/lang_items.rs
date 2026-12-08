use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    crate::println!("[kernel] Panic: {}", info);

    crate::sbi::shutdown(true);
}
