#![no_main]
#![no_std]

// Only for the empty QEMU guest in media.yml. No disk access or OS payload.
use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    loop { core::hint::spin_loop(); }
}

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(_: usize, _: usize) -> usize {
    for &byte in b"OXIDE_UEFI_FIXTURE_STARTED" {
        // QEMU debug console configured at port 0xe9 in the disposable guest.
        unsafe { asm!("out dx, al", in("dx") 0xe9u16, in("al") byte, options(nomem, nostack)); }
    }
    0
}
