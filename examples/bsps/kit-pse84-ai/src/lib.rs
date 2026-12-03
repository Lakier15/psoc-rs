// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except
// in compliance with the License. You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software distributed under the
// License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either
// express or implied. See the License for the specific language governing permissions and
// limitations under the License.

//! Board support for the PSOC™ Edge E84 AI Kit (KIT_PSE84_AI, MCU PSE846GPS2DBZC4A).
//!
//! Pin assignments are from the KIT_PSE84_AI user guide (002-41506 Rev. *B), tables 2 and 19:
//! - LED1 (green) on P10.7 and LED2 (blue) on P10.5, both active high.
//! - LED3 (RGB) on P20.6 (red), P20.4 (green), P20.5 (blue), active high.
//! - User button SW1 on P7.0, pulled to ground through 1 kΩ when pressed (active low).

#![no_std]

use psoc::{
    gpio::{self, Pin, PinConfig, PinState},
    sys::clock::{ClockConfig, SysClock},
};

pub struct Board {
    pub sysclk: SysClock,
    pub gpio: Gpio,
}

pub type Led1 = Pin<10, 7, gpio::mode::Strong>;
pub type Led2 = Pin<10, 5, gpio::mode::Strong>;
pub type LedRgbRed = Pin<20, 6, gpio::mode::Strong>;
pub type LedRgbGreen = Pin<20, 4, gpio::mode::Strong>;
pub type LedRgbBlue = Pin<20, 5, gpio::mode::Strong>;
pub type Button1 = Pin<7, 0, gpio::mode::PullUp>;

pub struct Gpio {
    pub led1: Led1,
    pub led2: Led2,
    pub led_rgb_red: LedRgbRed,
    pub led_rgb_green: LedRgbGreen,
    pub led_rgb_blue: LedRgbBlue,
    pub button1: Button1,
}

pub const CLOCK_CONFIG: ClockConfig = ClockConfig::DEFAULT;

/// LEDs on this kit are active high: start them low (off).
const LED_OFF: PinConfig = PinConfig {
    initial_output: PinState::Low,
    ..PinConfig::new()
};

pub fn init() -> Board {
    let device = psoc::device::Device::take();
    let mut clock = device.clock;
    clock.configure(&CLOCK_CONFIG, None);
    psoc::sys::embassy_time::init(device.mcwdt);

    let port7 = device
        .gpio
        .7
        .p0(
            gpio::mode::PullUp::<true>,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .initialize();
    // Let the button input settle after its pull-up is enabled. Arming a falling-edge wait right
    // away latches a spurious edge while the pin is still rising. Measured: 200 us is not enough,
    // 1 ms is; wait 5 ms for margin.
    psoc::sys::delay_microseconds(5_000);
    let port10 = device
        .gpio
        .10
        .p5(gpio::mode::Strong, LED_OFF)
        .p7(gpio::mode::Strong, LED_OFF)
        .initialize();
    let port20 = device
        .gpio
        .20
        .p4(gpio::mode::Strong, LED_OFF)
        .p5(gpio::mode::Strong, LED_OFF)
        .p6(gpio::mode::Strong, LED_OFF)
        .initialize();

    Board {
        sysclk: clock,
        gpio: Gpio {
            led1: port10.7,
            led2: port10.5,
            led_rgb_red: port20.6,
            led_rgb_green: port20.4,
            led_rgb_blue: port20.5,
            button1: port7.0,
        },
    }
}
