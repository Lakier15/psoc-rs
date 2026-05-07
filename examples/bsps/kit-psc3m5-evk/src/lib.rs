#![no_std]

use psoc::{
    gpio::{self, Pin, PinConfig, PinState},
    sys::clock::{ClockConfig, SysClock},
};

pub struct Board {
    pub sysclk: SysClock,
    pub gpio: Gpio,
}

pub type Led1 = Pin<8, 5, gpio::mode::Strong>;
pub type Led2 = Pin<8, 4, gpio::mode::Strong>;
pub type Button1 = Pin<5, 0, gpio::mode::HighZ>;
pub type Button2 = Pin<2, 0, gpio::mode::HighZ>;
pub struct Gpio {
    pub led1: Led1,
    pub led2: Led2,
    pub button1: Button1,
    pub button2: Button2,
}

pub const CLOCK_CONFIG: ClockConfig = ClockConfig::DEFAULT;

pub fn init() -> Board {
    let device = psoc::device::Device::take();
    let mut clock = device.clock;
    clock.configure(&CLOCK_CONFIG, None);
    psoc::sys::embassy_time::init(device.mcwdt);

    let port2 = device
        .gpio
        .2
        .p0(gpio::mode::HighZ::<true>, Default::default())
        .initialize();
    let port5 = device
        .gpio
        .5
        .p0(gpio::mode::HighZ::<true>, Default::default())
        .initialize();
    let port8 = device
        .gpio
        .8
        .p4(
            gpio::mode::Strong,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .p5(
            gpio::mode::Strong,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .initialize();

    Board {
        sysclk: clock,
        gpio: Gpio {
            led1: port8.5,
            led2: port8.4,
            button1: port5.0,
            button2: port2.0,
        },
    }
}
