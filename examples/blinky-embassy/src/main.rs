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

#![no_main]
#![no_std]

cfg_select! {
    feature = "cy8ckit-062s2-43012" => {
        use cy8ckit_062s2_43012 as bsp;
    },
    feature = "cy8cproto-062-4343w" => {
        use cy8cproto_062_4343w as bsp;
    },
    feature = "kit-psc3m5-evk" => {
        use kit_psc3m5_evk as bsp;
    },
    feature = "kit-pse84-ai" => {
        use kit_pse84_ai as bsp;
    },
    _ => error!{"No BSP configured"}
}

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_time::Delay;
use embedded_hal_async::delay::DelayNs;
use futures::{FutureExt, select_biased};
// global logger
use panic_probe as _; // global panic handler

use defmt::println;

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    println!("Hello, world!");
    let board = bsp::init();
    let mut led = board.gpio.led1;
    let mut button = board.gpio.button1;

    let delays = [100, 200, 500, 1000];
    let mut current_delay = 2;
    loop {
        led.toggle();

        let mut delay = Delay;
        select_biased! {
            _ = delay.delay_ms(delays[current_delay]).fuse() => {},
            _ = button.wait_for_falling_edge().fuse() => {
                current_delay = (current_delay + 1) % delays.len();
            }
        }
    }
}
