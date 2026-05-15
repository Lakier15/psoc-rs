//! Polyfill for feature(unsafe_pinned) (RFC 3467):
//! https://github.com/rust-lang/rust/issues/125735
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
#![allow(unused)]

use core::{cell::UnsafeCell, marker::PhantomPinned, pin::Pin, ptr};

/// Polyfill for UnsafePinned: a type which may be freely aliased even if you have an owned or
/// mutable reference to it.
/// https://doc.rust-lang.org/std/pin/struct.UnsafePinned.html
#[repr(transparent)]
pub struct UnsafePinned<T: ?Sized> {
    // Because UnsafePinned is not yet implemented, the compiler currently includes a hack: types
    // that are !Unpin may alias.
    _pin: PhantomPinned,

    value: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for UnsafePinned<T> {}
unsafe impl<T: Sync> Sync for UnsafePinned<T> {}

impl<T: ?Sized> UnsafePinned<T> {
    /// Constructs a new `UnsafePinned`.
    pub const fn new(value: T) -> UnsafePinned<T>
    where
        T: Sized,
    {
        UnsafePinned {
            value: UnsafeCell::new(value),
            _pin: PhantomPinned,
        }
    }

    /// Consumes the `UnsafePinned`, returning the inner value.
    pub fn into_inner(self) -> T
    where
        T: Sized,
    {
        self.value.into_inner()
    }

    /// Returns a pointer to the inner value.
    pub fn get_mut_pinned(self: Pin<&mut Self>) -> *mut T {
        unsafe { self.get_unchecked_mut().get_mut_unchecked() }
    }

    /// Returns a pointer to the inner value, without requiring a pinned reference.
    pub fn get_mut_unchecked(&mut self) -> *mut T {
        self.value.get()
    }

    /// Returns a pointer to the inner value.
    pub fn get(&self) -> *mut T {
        self.value.get()
    }

    pub const fn raw_get(this: *const UnsafePinned<T>) -> *mut T {
        unsafe { UnsafeCell::raw_get(this as *const _) }
    }

    pub const fn raw_get_mut(this: *mut UnsafePinned<T>) -> *mut T {
        unsafe { UnsafeCell::raw_get(this as *mut _) }
    }
}
