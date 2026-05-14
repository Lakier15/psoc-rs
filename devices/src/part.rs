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

use std::collections::HashMap;

use quote::quote;
use serde::Deserialize;

use crate::{DieDefinition, Feature, PeripheralConnection, PeripheralSignal};

#[derive(Deserialize)]
pub struct Part {
    pub silicon_id: u16,
    pub family_id: u16,

    pub flash_bytes: u32,
    pub sram_bytes: u32,

    pub gpios: Vec<Port>,
}

#[derive(Deserialize)]
pub struct Port(pub [Option<Pin>; 8]);

#[derive(Deserialize)]
pub struct Pin {}

impl Part {
    pub fn generate_device_file(&self, die: &DieDefinition) -> String {
        let features = die.features(&crate::build_feature_versions(crate::die::VALID_FEATURES));
        let mut connections_by_pin =
            HashMap::<(u8, u8), Vec<(&PeripheralSignal, &PeripheralConnection)>>::new();
        for conn in die.pin_connections() {
            for connection in conn.1 {
                connections_by_pin
                    .entry((connection.port, connection.pin))
                    .or_default()
                    .push((conn.0, connection));
            }
        }

        let default_function = |port, pin| {
            let mut functions = connections_by_pin
                .get(&(port, pin))
                .unwrap_or(const { &Vec::new() })
                .iter()
                .flat_map(|(signal, _)| {
                    match (signal.peripheral.as_str(), signal.signal.as_str()) {
                        ("debug600", "clk_swj_swclk_tclk") => {
                            Some(quote! { gpio::mode::debug::SwclkTck })
                        }
                        ("debug600", "swj_swdio_tms") => {
                            Some(quote! { gpio::mode::debug::SwdioTms })
                        }
                        ("debug600", "swj_swdoe_tdi") => Some(quote! { gpio::mode::debug::Tdi }),
                        ("debug600", "swj_swo_tdo") => Some(quote! { gpio::mode::debug::SwoTdo }),
                        _ => None,
                    }
                });

            if let Some(function) = functions.next() {
                assert!(
                    functions.next().is_none(),
                    "Multiple default functions for pin P{port}.{pin}"
                );
                function
            } else {
                quote! { gpio::mode::Disabled }
            }
        };

        let ports = self.gpios.iter().enumerate().map(|(port_num, port)| {
            let port_num = port_num as u8;
            let pins = port.0.iter().enumerate().map(|(pin_num, pin)| {
                let pin_num = pin_num as u8;
                if pin.is_some() {
                    default_function(port_num, pin_num)
                } else {
                    quote! { () }
                }
            });
            quote! {
                pub gpio::UnconfiguredPort<#port_num, #(#pins),*>
            }
        });

        let steal_ports =
            std::iter::repeat_n(quote! { gpio::UnconfiguredPort::steal() }, self.gpios.len());

        let mcwdt_instances = features
            .range(Feature("mcwdt0")..Feature("mcwdt8"))
            .map(|(f, _)| f.0.strip_prefix("mcwdt").unwrap().parse::<u8>().unwrap())
            .collect::<Vec<_>>();
        let mcwdt_definition = if !mcwdt_instances.is_empty() {
            quote! {
                pub mcwdt: (#(sys::watchdog::mcwdt::MultiWdt<#mcwdt_instances>),*)
            }
        } else {
            quote! {}
        };
        let steal_mcwdts = if !mcwdt_instances.is_empty() {
            quote! {
                mcwdt: (#(sys::watchdog::mcwdt::MultiWdt::<#mcwdt_instances>::steal()),*),
            }
        } else {
            quote! {}
        };

        let output = quote! {
            use psoc_drivers::*;

            /// The device structure, which contains all peripherals present on the device.
            #[allow(unused_parens)]
            pub struct Device {
                pub clock: sys::clock::SysClock,
                pub gpio: Gpio,
                #mcwdt_definition,
            }

            /// The GPIOs available on the device.
            pub struct Gpio (
                #(#ports),*
            );

            impl Device {
                /// Unsafely obtains a `Device` instance.
                ///
                /// # Safety
                ///
                /// The caller is responsible for ensuring that hardware resources are not accessed
                /// concurrently.
                pub unsafe fn steal() -> Self {
                    unsafe {
                        Self {
                            clock: sys::clock::SysClock::steal(),
                            gpio: Gpio(#(#steal_ports),*),
                            #steal_mcwdts
                        }
                    }
                }
            }
        };

        prettyplease::unparse(&syn::parse2(output).unwrap())
    }
}
