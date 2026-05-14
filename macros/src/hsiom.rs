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

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::Parse;

struct Input {
    name: syn::Ident,
    instance: Option<syn::Ident>,
    peripheral: syn::Ident,
    signal: syn::Ident,
    pin_mode: syn::Expr,
    doc: Option<syn::LitStr>,
}

impl Parse for Input {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        // parse Name<Generics>, peripheral.signal, drive_mode
        let name: syn::Ident = input.parse()?;
        let instance = if input.peek(syn::Token![<]) {
            input.parse::<syn::Token![<]>()?;
            let instance = input.parse::<syn::Ident>()?;
            input.parse::<syn::Token![>]>()?;
            Some(instance)
        } else {
            None
        };
        input.parse::<syn::Token![,]>()?;
        let peripheral: syn::Ident = input.parse()?;
        input.parse::<syn::Token![.]>()?;
        let signal: syn::Ident = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let pin_mode: syn::Expr = input.parse()?;
        let doc = if input.peek(syn::Token![,]) {
            input.parse::<syn::Token![,]>()?;
            Some(input.parse::<syn::LitStr>()?)
        } else {
            None
        };
        Ok(Self {
            name,
            instance,
            peripheral,
            signal,
            pin_mode,
            doc,
        })
    }
}

pub fn hsiom(args: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(args as Input);

    let signal = psoc_devices::PeripheralSignal {
        peripheral: input.peripheral.to_string(),
        signal: input.signal.to_string(),
    };

    let pin_mode_struct = input.name;
    let pin_trait = syn::Ident::new(&format!("{}Pin", pin_mode_struct), pin_mode_struct.span());
    let base_mode = input.pin_mode;

    let generic_params = if let Some(instance) = &input.instance {
        quote! { <const #instance: u8> }
    } else {
        quote! {}
    };

    let doc = input.doc.map(|doc| doc.value()).unwrap_or_else(|| {
        format!(
            "A pin connected to the `{}.{}` signal",
            input.peripheral, input.signal
        )
    });
    let mut doc_uppercase = doc.clone();
    doc_uppercase[..doc.ceil_char_boundary(1)].make_ascii_uppercase();

    let krate = match std::env::var("CARGO_PKG_NAME") {
        Ok(name) if name == "psoc-drivers" => quote! { crate },
        _ => quote! { psoc_drivers },
    };

    let impl_for_die = |die: &psoc_devices::DieDefinition| -> Result<TokenStream, String> {
        let connections = die.pin_connections().get(&signal).ok_or_else(|| {
            format!(
                "Signal {}.{} not found in die {}",
                input.peripheral, input.signal, die.name
            )
        })?;

        if input.instance.is_none() && connections.len() > 1 {
            return Err(format!(
                "Signal {}.{} must be instanced in die {}",
                input.peripheral, input.signal, die.name
            ));
        }

        let mut instances_seen = HashMap::<u8, u32>::new();

        let impls = connections.iter().map(|connection| {
            let instance = connection.instance;
            let instance = if input.instance.is_some() {
                quote! { <#instance> }
            } else {
                quote! {}
            };
            let port = connection.port;
            let pin = connection.pin;
            let selector = connection.port_sel_value as u32;

            let pin_mode_impl = if let Some(prev) = instances_seen.insert(connection.instance, selector) {
                if prev != selector {
                    panic!(
                        "Inconsistent selector values {}[{}].{} in die {}: {} vs {}",
                        input.peripheral, connection.instance, input.signal, die.name, prev, selector
                    );
                }
                quote! {}
            } else {
                quote! {
                    impl #krate::gpio::PinMode for #pin_mode_struct #instance {
                        const DRIVE_MODE: #krate::gpio::DriveMode = #base_mode::DRIVE_MODE;
                        const INPUT_BUFFER: bool = #base_mode::INPUT_BUFFER;
                        const IO_SELECTOR: #krate::gpio::IoSelector = unsafe { core::mem::transmute::<u32, #krate::gpio::IoSelector>(#selector) };
                    }
                }
            };

            quote! {
                #pin_mode_impl
                impl #pin_trait #instance for crate::gpio::Pin<#port, #pin, #pin_mode_struct #instance> {}
            }
        });

        Ok(impls.collect())
    };

    let impls_per_die: Vec<(&'static str, TokenStream)> = psoc_devices::DICE
        .iter()
        .map(|die| {
            (
                die.name,
                impl_for_die(die).unwrap_or_else(|e| {
                    quote! {
                        compile_error!(#e);
                    }
                    .into()
                }),
            )
        })
        .collect();

    let cfg_branches = impls_per_die.iter().map(|(die_name, impls)| {
        quote! {
            die = #die_name => { #impls },
        }
    });

    quote! {
        #[doc = #doc_uppercase]
        pub trait #pin_trait #generic_params {}

        #[derive(Default, Copy,Clone)]
        #[doc = concat!("Pin mode for ", #doc)]
        pub struct #pin_mode_struct #generic_params;

        cfg_select! {
            #(#cfg_branches)*
        }
    }
    .into()
}
