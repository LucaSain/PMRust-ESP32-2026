#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]



use defmt::{error, info};
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::timer::timg::TimerGroup;
use {esp_backtrace as _, esp_println as _};

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
esp_bootloader_esp_idf::esp_app_desc!();

enum MorseSymbol {
    Dot,
    Dash,
}

const MORSE_CODE: [(char, &[MorseSymbol]); 36] = [
    ('A', &[MorseSymbol::Dot, MorseSymbol::Dash]),
    ('B', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('C', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dot]),
    ('D', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('E', &[MorseSymbol::Dot]),
    ('F', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dot]),
    ('G', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot]),
    ('H', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('I', &[MorseSymbol::Dot, MorseSymbol::Dot]),
    ('J', &[MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('K', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dash]),
    ('L', &[MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('M', &[MorseSymbol::Dash, MorseSymbol::Dash]),
    ('N', &[MorseSymbol::Dash, MorseSymbol::Dot]),
    ('O', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('P', &[MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot]),
    ('Q', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dash]),
    ('R', &[MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dot]),
    ('S', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('T', &[MorseSymbol::Dash]),
    ('U', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash]),
    ('V', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash]),
    ('W', &[MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('X', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash]),
    ('Y', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('Z', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('0', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('1', &[MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('2', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('3', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash, MorseSymbol::Dash]),
    ('4', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dash]),
    ('5', &[MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('6', &[MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('7', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('8', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot, MorseSymbol::Dot]),
    ('9', &[MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dash, MorseSymbol::Dot]),
];

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    // init peripherals
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // allocate heap
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    // timer / clock
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    info!("Embassy initialized!");

    // ==========================================================
    // COMMENTED OUT CODE (Converted to ESP32 API)
    // ==========================================================

    // --- Button & LED Toggle Example ---
    // let mut pin = Output::new(peripherals.GPIO12, Level::High, OutputConfig::default());
    // let mut opin = Input::new(peripherals.GPIO13, InputConfig::default().with_pull(Pull::Up));
    // info!("Enter Loop");
    //
    // loop {
    //     opin.wait_for_low().await; //ex6
    //
    //     if opin.is_high() {
    //         info!("");
    //     } else {
    //         info!("Pressed");
    //         pin.set_high();
    //         wait(100).await;
    //         pin.set_low();
    //         wait(100).await;
    //         pin.set_high();
    //         wait(100).await;
    //         pin.set_low();
    //     }
    //
    //     wait(300).await;
    //     info!("High");
    //     pin.set_high();
    //     wait(300).await;
    //     pin.set_low();
    //     info!("Low");
    // }

    // --- Traffic Light Example ---
    // let mut RED = Output::new(peripherals.GPIO12, Level::High, OutputConfig::default());
    // let mut YELLOW = Output::new(peripherals.GPIO13, Level::High, OutputConfig::default());
    // let mut BLUE = Output::new(peripherals.GPIO14, Level::High, OutputConfig::default());
    // let mut GREEN = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());
    //
    // loop {
    //     wait(1000).await;
    //     YELLOW.set_high();
    //     RED.set_low();
    //     wait(3000).await;
    //     RED.set_high();
    //     GREEN.set_low();
    //     wait(3000).await;
    //     GREEN.set_high();
    //     YELLOW.set_low();
    // }

    // --- Single Morse Symbol Example ---
    // let mut RED = Output::new(peripherals.GPIO12, Level::High, OutputConfig::default());
    // let mut YELLOW = Output::new(peripherals.GPIO13, Level::High, OutputConfig::default());
    // let mut GREEN = Output::new(peripherals.GPIO14, Level::High, OutputConfig::default());
    //
    // let mut symbol = MorseSymbol::Dash;
    //
    // loop {
    //     match symbol {
    //         MorseSymbol::Dot => {
    //             GREEN.set_low();
    //             wait(500).await;
    //             GREEN.set_high();
    //         }
    //         MorseSymbol::Dash => {
    //             GREEN.set_low();
    //             RED.set_low();
    //             YELLOW.set_low();
    //             wait(500).await;
    //             GREEN.set_high();
    //             RED.set_high();
    //             YELLOW.set_high();
    //         }
    //     }
    //     wait(1000).await;
    // }

    // ==========================================================
    // ACTIVE CODE
    // ==========================================================

    let mut RED = Output::new(peripherals.GPIO12, Level::High, OutputConfig::default());
    let mut YELLOW = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());
    let mut GREEN = Output::new(peripherals.GPIO5, Level::High, OutputConfig::default());

    let text = "I am good";
    loop {
        for ch in text.chars() {
            if let Some((_c, code)) = MORSE_CODE
                .iter()
                .find(|&&(c, _)| c == ch.to_ascii_uppercase())
            {
                info!("{}: ", ch);
                for symbol in *code {
                    match symbol {
                        MorseSymbol::Dot => {
                            GREEN.set_low();
                            wait(500).await;
                            GREEN.set_high();
                        }
                        MorseSymbol::Dash => {
                            GREEN.set_low();
                            RED.set_low();
                            YELLOW.set_low();
                            wait(500).await;
                            GREEN.set_high();
                            RED.set_high();
                            YELLOW.set_high();
                        }
                    }
                    wait(1000).await;
                }
            } else if ch == ' ' {
                info!("(space)");
            }
        }
    }
}

async fn wait(time: u64) {
    Timer::after(Duration::from_millis(time)).await;
}