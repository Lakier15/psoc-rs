// Copyright (c) 2026, Infineon Technologies AG or an affiliate of Infineon Technologies AG.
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

#![no_std]

use psoc::{
    gpio::{self, Pin, PinConfig, PinState},
    sys::clock::{ClockConfig, SysClock},
};

pub struct Board {
    pub sysclk: SysClock,
    pub gpio: Gpio,
}

pub type Led1 = Pin<1, 5, gpio::mode::Strong>;
pub type Led2 = Pin<11, 1, gpio::mode::Strong>;
pub type RgbRed = Pin<1, 1, gpio::mode::Strong>;
pub type RgbGreen = Pin<0, 5, gpio::mode::Strong>;
pub type RgbBlue = Pin<7, 3, gpio::mode::Strong>;
pub type Button1 = Pin<0, 4, gpio::mode::HighZ>;
pub type Button2 = Pin<1, 4, gpio::mode::HighZ>;
pub struct Gpio {
    pub led1: Led1,
    pub led2: Led2,
    pub rgb_red: RgbRed,
    pub rgb_green: RgbGreen,
    pub rgb_blue: RgbBlue,
    pub button1: Button1,
    pub button2: Button2,
}

pub const CLOCK_CONFIG: ClockConfig = ClockConfig::DEFAULT;

pub fn init() -> Board {
    let device = psoc::device::Device::take();
    let mut clock = device.clock;
    clock.configure(&CLOCK_CONFIG, None);
    psoc::sys::embassy_time::init(device.mcwdt.1);

    let port0 = device
        .gpio
        .0
        .p4(gpio::mode::HighZ, PinConfig::default())
        .p5(
            gpio::mode::Strong,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .initialize();
    let port1 = device
        .gpio
        .1
        .p1(
            gpio::mode::Strong,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .p4(gpio::mode::HighZ, PinConfig::default())
        .p5(
            gpio::mode::Strong,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .initialize();
    let port7 = device
        .gpio
        .7
        .p3(
            gpio::mode::Strong,
            PinConfig {
                initial_output: PinState::High,
                ..Default::default()
            },
        )
        .initialize();
    let port11 = device
        .gpio
        .11
        .p1(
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
            led1: port1.5,
            led2: port11.1,
            rgb_red: port1.1,
            rgb_green: port0.5,
            rgb_blue: port7.3,
            button1: port0.4,
            button2: port1.4,
        },
    }
}
