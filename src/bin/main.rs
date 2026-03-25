#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
holding buffers for the duration of a data transfer."
)]

#![deny(clippy::large_stack_frames)]


use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::analog::adc::Adc;
use esp_hal::clock::CpuClock;
use esp_hal::ledc::channel::ChannelIFace;
use esp_hal::ledc::timer::TimerIFace;
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;
use {esp_backtrace as _, esp_println as _};
use esp_hal::ledc::{LSGlobalClkSource,HighSpeed, Ledc, LowSpeed, channel, timer};
use esp_hal::gpio::DriveMode;
use esp_hal::analog::adc:: { AdcConfig, Attenuation};
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};

extern crate alloc;


// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!(); //generated with esp-generate


#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]

use embedded_hal::pwm::SetDutyCycle;
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {


    // init peripherals

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);



    // to control led brightness we will use led controller specific pwm
    // see https://esp32.implrust.com/core-concepts/pwm/led-pwm-controller.html
    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
    let mut lstimer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    lstimer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty5Bit,
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_khz(24),
        }).unwrap();

    //allocate heap - esp-generate
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);


    //timer / clock
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);


    // EXERCISE 1 & 2
    // let led = peripherals.GPIO3; //onboard led
    //
    // let mut channel0 = ledc.channel(channel::Number::Channel0, led);
    // channel0
    //     .configure(channel::config::Config {
    //         timer: &lstimer0,
    //         duty_pct: 0,
    //         drive_mode: DriveMode::PushPull,
    //     })
    //     .unwrap();



    // EXERCISE 2
    // let analog_pin = peripherals.GPIO2; // link the potentiometer to this
    // let mut adc1_config = AdcConfig::new();
    // let mut pin = adc1_config.enable_pin(analog_pin, Attenuation::_11dB);
    // let mut adc1 = Adc::new(peripherals.ADC1,adc1_config);



    // // EXERCISE 3
    // let redPin = peripherals.GPIO4; // check schematic for pinning and pwm channel.
    // let greenPin = peripherals.GPIO5;
    // let bluePin = peripherals.GPIO3; //onboard led
    // let mut redPWM = ledc.channel(channel::Number::Channel0, redPin);
    // redPWM
    //     .configure(channel::config::Config {
    //         timer: &lstimer0,
    //         duty_pct: 0,
    //         drive_mode: DriveMode::PushPull,
    //     })
    //     .unwrap();
    //
    // let mut greenPWM = ledc.channel(channel::Number::Channel1, greenPin);
    // greenPWM
    //     .configure(channel::config::Config {
    //         timer: &lstimer0,
    //         duty_pct: 0,
    //         drive_mode: DriveMode::PushPull,
    //     })
    //     .unwrap();
    //
    //
    // let mut bluePWM = ledc.channel(channel::Number::Channel0, bluePin);
    // bluePWM
    //     .configure(channel::config::Config {
    //         timer: &lstimer0,
    //         duty_pct: 0,
    //         drive_mode: DriveMode::PushPull,
    //     })
    //     .unwrap();
    //
    //
    //
    // //would be interesting to declare these more automatically using FP.
    //
    //
    // let mut button = Input::new(peripherals.GPIO13, InputConfig::default().with_pull(Pull::Up));;
    // let mut index = 0;
    let mut servo = peripherals.GPIO33;
    let mut hstimer0 = ledc.timer::<HighSpeed>(timer::Number::Timer0);
    hstimer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty12Bit,
            clock_source: timer::HSClockSource::APBClk,
            frequency: Rate::from_hz(50),
        })
        .unwrap();

    let mut channel0 = ledc.channel(channel::Number::Channel0, servo.reborrow());
    channel0
        .configure(channel::config::Config {
            timer: &hstimer0,
            duty_pct: 10,
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();

    let max_duty_cycle = channel0.max_duty_cycle() as u32;

    // Minimum duty (2.5%)
    // For 12bit -> 25 * 4096 /1000 => ~ 102
    let min_duty = (25 * max_duty_cycle) / 1000;
    // Maximum duty (12.5%)
    // For 12bit -> 125 * 4096 /1000 => 512
    let max_duty = (125 * max_duty_cycle) / 1000;
    // 512 - 102 => 410
    let duty_gap = max_duty - min_duty;

    // Embedded Async. For now we will ignore since we are executing blocking code. Cooperative Concurrency is yet amazing.
    let _ = spawner;
    info!("Embassy initialized!");

    loop {
        // info!("Exercise 1");
        // channel0.start_duty_fade(25, 25, 1000).unwrap();
        // while channel0.is_duty_fade_running() {}
        // wait(2000).await;
        //
        // info!("Exercise 1");
        // for i in 1..10 {
        //     channel0.start_duty_fade((i-1)*10, i*10, 1).unwrap();
        //     while channel0.is_duty_fade_running() {}
        //     wait(1000).await;
        // }
        // info!("Exercise 2");
        // let pin_value: u16 = nb::block!(adc1.read_oneshot(&mut pin)).unwrap_or_else(|_| { 0 });
        // channel0.set_duty((pin_value % 100) as u8).unwrap(); //adjust based on read voltage, should be 3300
        // wait(100).await;

        // info!("Exercise 3");
        // button.wait_for_low().await;
        // index  = (index +1)%3;
        // match(index){
        //     0 => {
        //         index = 1;
        //         redPWM.start_duty_fade(0, 100, 1).unwrap();
        //         greenPWM.set_duty(0).unwrap();
        //         bluePWM.set_duty(0).unwrap();
        //     }
        //     1=>{
        //         greenPWM.start_duty_fade(0, 100, 1).unwrap();
        //         redPWM.set_duty(0).unwrap();
        //         bluePWM.set_duty(0).unwrap();
        //     }
        //     2=>{
        //         bluePWM.start_duty_fade(0, 100, 1).unwrap();
        //         redPWM.set_duty(0).unwrap();
        //         greenPWM.set_duty(0).unwrap();
        //     }
        //     _ => {
        //         index = 0;
        //     }
        // }

        for deg in 0..=180 {
            let duty = duty_from_angle(deg, min_duty, duty_gap);
            channel0.set_duty_cycle(duty).unwrap();
            wait(10).await;
        }
        wait(500).await;

        for deg in (0..=180).rev() {
            let duty = duty_from_angle(deg, min_duty, duty_gap);
            channel0.set_duty_cycle(duty).unwrap();
            wait(10).await;
        }
        wait(500).await;

    }
}


fn duty_from_angle(deg: u32, min_duty: u32, duty_gap: u32) -> u16 {
    let duty = min_duty + ((deg * duty_gap) / 180);
    duty as u16
}
async fn wait(time: u64) {
    Timer::after(Duration::from_millis(time)).await;
}