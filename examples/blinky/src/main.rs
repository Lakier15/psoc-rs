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

use defmt_rtt as _; // global logger
use panic_probe as _; // global panic handler

use defmt::println;
use psoc::sys::delay_microseconds;

#[cortex_m_rt::entry]
fn main() -> ! {
    println!("Hello, world!");
    let board = bsp::init();
    let mut led = board.gpio.led1;
    loop {
        led.toggle();
        delay_microseconds(500_000);
    }
}
