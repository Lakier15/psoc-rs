#![no_main]
#![no_std]

cfg_select! {
    feature = "cy8ckit-062s2-43012" => {
        use cy8ckit_062s2_43012 as bsp;
    },
    feature = "kit-psc3m5-evk" => {
        use kit_psc3m5_evk as bsp;
    },
    _ => error!{"No BSP configured"}
}

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_time::Delay;
use embedded_hal_async::delay::DelayNs;
// global logger
use panic_probe as _; // global panic handler

use defmt::println;

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    println!("Hello, world!");
    let board = bsp::init();
    let mut led = board.gpio.led1;
    loop {
        led.toggle();
        Delay.delay_ms(500).await;
    }
}
