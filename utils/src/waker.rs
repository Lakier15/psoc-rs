//! An unbounded queue of Wakers implemented using an intrusive doubly-linked list.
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

use core::{pin::Pin, task::Waker};

use critical_section::CriticalSection;

use crate::registry::{Registration, Registry};

pub struct WakerRegistry(Registry<Option<Waker>>);
pub struct WakerRegistration(Registration<Option<Waker>>);

impl WakerRegistry {
    pub const fn new() -> Self {
        WakerRegistry(Registry::new())
    }

    fn registry(self: Pin<&Self>) -> Pin<&Registry<Option<Waker>>> {
        unsafe {
            // SAFETY: pin projection
            self.map_unchecked(|s| &s.0)
        }
    }

    /// Adds a waker to the waker registry.
    pub fn insert<'s: 'a, 'a>(
        self: Pin<&'s Self>,
        registration: Pin<&'a mut WakerRegistration>,
        waker: Waker,
        cs: CriticalSection,
    ) {
        unsafe {
            let registration = registration.registration();

            // SAFETY: we have a mutable reference to the registration, and we're in a critical section so
            // it can't be accessed by the queue
            *registration.get_unchecked() = Some(waker);

            self.registry().insert(cs, registration);
        }
    }

    /// Wakes all wakers in the registry.
    pub fn wake(self: Pin<&Self>, cs: CriticalSection) {
        self.registry().drain(cs, |waker| unsafe {
            // SAFETY: waker is valid, and we immediately move out of it so no aliasing concerns
            if let Some(waker) = (*waker).take() {
                waker.wake();
            }
        })
    }
}

impl WakerRegistration {
    pub const fn new() -> Self {
        WakerRegistration(Registration::new(None))
    }

    fn registration(self: Pin<&mut Self>) -> Pin<&mut Registration<Option<Waker>>> {
        unsafe {
            // SAFETY: pin projection
            self.map_unchecked_mut(|s| &mut s.0)
        }
    }
}

impl Default for WakerRegistration {
    fn default() -> Self {
        WakerRegistration::new()
    }
}

impl Default for WakerRegistry {
    fn default() -> Self {
        WakerRegistry::new()
    }
}
