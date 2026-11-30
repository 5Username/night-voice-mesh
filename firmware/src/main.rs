// Night-Voice Mesh — ESP32-C3 Embassy bring-up skeleton
// Minimal blink + I2S RX contract + metadata TX path.
// Raw audio never leaves the node.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod dsp;
mod classifier;
mod night;
mod radio;
mod packet;
mod i2s_mic;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::gpio::{Level, Output};
use esp_hal::timer::timg::TimerGroup;
use esp_hal::clock::CpuClock;

use classifier::{classify, EventClass};
use dsp::FeatureVector;
use packet::EventPacket;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// ---------------------------------------------------------------------------
// Real embassy entry point structure.
// Uncomment and adjust once the board is connected and espflash is available.
// ---------------------------------------------------------------------------

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // --- Clock & peripherals (ESP32-C3) ------------------------------------
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    // embassy_time bind would go here in full setup

    // --- Minimal blink (board bring-up proof) -----------------------------
    // Adjust GPIO to the actual LED pin on your ESP32-C3 board / module.
    let mut led = Output::new(peripherals.GPIO8, Level::Low);

    // Spawn concurrent tasks
    spawner.spawn(blink_task(led)).ok();
    spawner.spawn(analysis_task()).ok();
    // spawner.spawn(i2s_rx_task(...)).ok();
    // spawner.spawn(radio_tx_task(...)).ok();

    // Main task can sleep; work happens in spawned tasks
    loop {
        Timer::after(Duration::from_secs(60)).await;
    }
}

#[embassy_executor::task]
async fn blink_task(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(200)).await;
        led.set_low();
        Timer::after(Duration::from_millis(800)).await;
    }
}

#[embassy_executor::task]
async fn analysis_task() {
    let mut window = [0i16; 512];
    loop {
        if night::is_night() {
            if i2s_mic::read_window(&mut window).is_ok() {
                let features = dsp::extract_features(&window);
                let result = classify(&features);
                if result.confidence >= classifier::threshold_for(result.class)
                    && result.class != EventClass::None
                {
                    let pkt = EventPacket::from_classification(result, features);
                    let _ = radio::send_metadata_packet(&pkt);
                }
            }
            window.fill(0); // never retain raw samples
        }
        Timer::after(Duration::from_millis(100)).await;
    }
}

// Fallback for host-side compile checks when embassy macros are not active
#[cfg(not(target_os = "none"))]
#[no_mangle]
pub extern "C" fn main() -> ! {
    loop {}
}
