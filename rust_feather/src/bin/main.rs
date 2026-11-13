
#![no_std]
#![no_main]

use esp_hal::{
    clock::CpuClock,
    gpio::{Level, Output, OutputConfig},
    main,
    time::{Duration, Instant},
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// REQUIRED - ESP-IDF bootloader
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default()
        .with_cpu_clock(CpuClock::max());

    let peripherals = esp_hal::init(config);

    let mut led = Output::new(
        peripherals.GPIO13,
        Level::Low,
        OutputConfig::default(),
    );

    loop {
        led.set_high();

        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(1000) {}

        led.set_low();

        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(1000) {}
    }
}
