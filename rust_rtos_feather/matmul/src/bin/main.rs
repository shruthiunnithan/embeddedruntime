#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

//AI assistance used for RTOS implementation and Embassy integration 

use core::arch::asm;
use core::fmt::Write;
use core::hint::black_box;
use core::sync::atomic::{AtomicU32, Ordering};
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::{
    clock::CpuClock,
    time::Instant,
    timer::timg::TimerGroup,
    usb::usb_serial_jtag::UsbSerialJtag,
};

const N: usize = 32;
const WARMUP: usize = 10;
const ITERATIONS: usize = 200;

//For background task
static HEARTBEATS: AtomicU32 = AtomicU32::new(0);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// REQUIRED - ESP-IDF bootloader
esp_bootloader_esp_idf::esp_app_desc!();

//Xtensa cycle counter 
#[inline(always)]
fn read_ccount() -> u32 {
    let ccount: u32;
    unsafe {
        asm!("rsr.ccount {0}", out(reg) ccount, options(nostack, nomem, preserves_flags));
    }
    ccount
}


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

fn matrix_checksum(c: &[[u32; N]; N]) -> u32 {
    let mut sum: u32 = 0;
    for row in c.iter() {
        for &val in row.iter() {
            sum = sum.wrapping_add(val);
        }
    }
    sum
}

// Background task 
#[embassy_executor::task]
async fn heartbeat_task() {
    loop {
        HEARTBEATS.fetch_add(1, Ordering::Relaxed);
        Timer::after(Duration::from_millis(1)).await;
    }
}
// Main is first async function
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // Phase 1: Bootloader + pre-main language/executor startup (SYSTIMER ticks at 16 MHz before init)
    let boot_us = Instant::now().duration_since_epoch().as_micros() / 16;

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let mut serial = UsbSerialJtag::new(peripherals.USB_DEVICE);

    // Phase 2: Hardware/clock/timer/USB initialization
    let after_hw_us = Instant::now().duration_since_epoch().as_micros();
    let hw_init_us = after_hw_us.saturating_sub(boot_us);

    // Phase 3: RTOS scheduler + task spawn initialization
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);
    spawner.spawn(heartbeat_task().expect("spawn heartbeat_task"));

    let after_rtos_us = Instant::now().duration_since_epoch().as_micros();
    let rtos_init_us = after_rtos_us.saturating_sub(after_hw_us);
    let ready_us = after_rtos_us;

    // Time for Serial Monitor to attach 
    Timer::after(Duration::from_millis(2000)).await;

    let mut a = [[0u32; N]; N];
    let mut b = [[0u32; N]; N];
    let mut c = [[0u32; N]; N];

    for i in 0..N {
        for j in 0..N {
            a[i][j] = (i as u32) * 31 + (j as u32) * 17 + 1;
            b[i][j] = (i as u32) * 13 + (j as u32) * 7 + 3;
        }
    }

    for _ in 0..WARMUP {
        matmul(black_box(&a), black_box(&b), black_box(&mut c));
    }

    let mut cycles_log = [0u32; ITERATIONS];

    for slot in cycles_log.iter_mut() {
        // Yield briefly between runs for RTOS scheduler and background tasks
        Timer::after(Duration::from_micros(200)).await;

        let start = read_ccount();
        matmul(black_box(&a), black_box(&b), black_box(&mut c));
        let end = read_ccount();

        *slot = end.wrapping_sub(start);
    }

    let checksum = matrix_checksum(black_box(&c));
    let hb = HEARTBEATS.load(Ordering::Relaxed);

    let _ = writeln!(
        serial,
        "# lang=rust_rtos,matrix_n={N},iters={ITERATIONS},checksum={checksum},heartbeats={hb},boot_us={boot_us},hw_init_us={hw_init_us},rtos_init_us={rtos_init_us},ready_us={ready_us}"
    );
    let _ = writeln!(serial, "lang,iter,cycles");
    for (iter, &cycles) in cycles_log.iter().enumerate() {
        let _ = writeln!(serial, "rust_rtos,{iter},{cycles}");
    }
    let _ = writeln!(serial, "# DONE");

    loop {
        Timer::after(Duration::from_millis(1000)).await;
    }
}
