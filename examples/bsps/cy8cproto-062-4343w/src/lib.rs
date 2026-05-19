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

pub type Led1 = Pin<13, 7, gpio::mode::Strong>;
pub type Button1 = Pin<0, 4, gpio::mode::HighZ<true>>;
pub struct Gpio {
    pub led1: Led1,
    pub button1: Button1,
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
        .p4(gpio::mode::HighZ::<true>, PinConfig::default())
        .initialize();
    let port13 = device
        .gpio
        .13
        .p7(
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
            led1: port13.7,
            button1: port0.4,
        },
    }
}
