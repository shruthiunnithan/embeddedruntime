#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

//AI assistance used for main funcion and understanding syntax and semantics of Rust for certain operations.

use core::arch::asm;
use core::fmt::Write;
use core::hint::black_box;
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    main,
    usb::usb_serial_jtag::UsbSerialJtag,
};

const N: usize = 32;
const WARMUP: usize = 10;
const ITERATIONS: usize = 200;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// REQUIRED - ESP-IDF bootloader
esp_bootloader_esp_idf::esp_app_desc!();

/// Xtensa cycle counter
#[inline(always)]
fn read_ccount() -> u32 {
    let ccount: u32;
    unsafe {
        asm!("rsr.ccount {0}", out(reg) ccount, options(nostack, nomem, preserves_flags));
    }
    ccount
}

// 32x32 MM
#[inline(never)]
fn matmul(a: &[[u32; N]; N], b: &[[u32; N]; N], c: &mut [[u32; N]; N]) {
    for i in 0..N {
        for j in 0..N {
            let mut sum: u32 = 0;
            for k in 0..N {
                sum = sum.wrapping_add(a[i][k].wrapping_mul(b[k][j]));
            }
            c[i][j] = sum;
        }
    }
}

//Sanity check
fn matrix_checksum(c: &[[u32; N]; N]) -> u32 {
    let mut sum: u32 = 0;
    for row in c.iter() {
        for &val in row.iter() {
            sum = sum.wrapping_add(val);
        }
    }
    sum
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let mut serial = UsbSerialJtag::new(peripherals.USB_DEVICE);
    let delay = Delay::new();

    // Give host serial monitor time to attach after reset/flash
    delay.delay_millis(2000);

    let mut a = [[0u32; N]; N];
    let mut b = [[0u32; N]; N];
    let mut c = [[0u32; N]; N];

    for i in 0..N {
        for j in 0..N {
            a[i][j] = (i as u32) * 31 + (j as u32) * 17 + 1;
            b[i][j] = (i as u32) * 13 + (j as u32) * 7 + 3;
        }
    }

    // Warm up instruction/data caches before measuring
    for _ in 0..WARMUP {
        matmul(black_box(&a), black_box(&b), black_box(&mut c));
    }

    let mut cycles_log = [0u32; ITERATIONS];

    for slot in cycles_log.iter_mut() {
        let elapsed = critical_section::with(|_cs| {
            let start = read_ccount();
            matmul(black_box(&a), black_box(&b), black_box(&mut c));
            let end = read_ccount();
            end.wrapping_sub(start)
        });
        *slot = elapsed;
    }

    let checksum = matrix_checksum(black_box(&c));

    let _ = writeln!(serial, "# lang=rust,matrix_n={N},iters={ITERATIONS},checksum={checksum}");
    let _ = writeln!(serial, "lang,iter,cycles");
    for (iter, &cycles) in cycles_log.iter().enumerate() {
        let _ = writeln!(serial, "rust,{iter},{cycles}");
    }
    let _ = writeln!(serial, "# DONE");

    loop {
        delay.delay_millis(1000);
    }
}
