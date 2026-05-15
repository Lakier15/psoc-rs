//! This module implements an intrusive doubly-linked list for maintaing a registration of objects
//! in a heapless environment.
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

#[cfg(test)]
mod test;

use core::{
    cell::UnsafeCell,
    marker::{PhantomData, PhantomPinned},
    pin::{Pin, pin},
    ptr::null_mut,
};

use crate::UnsafePinned;
use critical_section::{CriticalSection, Mutex};

/// A registry of objects of type T.
pub struct Registry<T>(Mutex<UnsafePinned<Link<T>>>);

unsafe impl<T: Send> Send for Registry<T> {}
unsafe impl<T: Sync> Sync for Registry<T> {}

/// An entry wich may be inserted into a registry.
//
// Note that the contents of the Registration are generally only safe to access inside of a
// critical section, but we do not use a critical_section::Mutex because it's safe to skip the
// crtitical section when the field is known to be unregistered and uniquely referenced.
pub struct Registration<T>(UnsafeCell<UnsafePinned<RegistrationInner<T>>>);

impl<T> Registry<T> {
    /// Creates an empty registry.
    pub const fn new() -> Self {
        Registry(Mutex::new(UnsafePinned::new(Link::new())))
    }
}

impl<T> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Registration<T> {
    /// Creates a new, unregistered registration.
    pub const fn new(inner: T) -> Self
    where
        T: Sized,
    {
        Registration(UnsafeCell::new(UnsafePinned::new(RegistrationInner::new(
            inner,
        ))))
    }

    /// Returns a pointer to the contents of this registration.
    ///
    /// # Safety
    ///
    /// The registration may be referenced by a registry, so the safety requirements are similar to
    /// UnsafeCell::get.
    pub fn get_unchecked(&self) -> *mut T {
        unsafe { &raw mut (*UnsafePinned::raw_get_mut(self.0.get())).inner }
    }
}

impl<T: Default> Default for Registration<T> {
    fn default() -> Self {
        Registration::new(T::default())
    }
}

#[repr(C)]
struct RegistrationInner<T> {
    link: Link<T>,
    inner: T,
}

/// The previous and next pointers of a registration.
/// The registrations form a circular list, and the registry contains the head link (which has no associated
/// registration).
///
/// If you're sure a link is not the head, you can cast a *mut Link<T> to an *mut
/// RegistrationInner<T>
struct Link<T> {
    next: *mut Link<T>,
    prev: *mut Link<T>,
    _pin: PhantomPinned,
    _t: PhantomData<T>,
}

impl<T> Link<T> {
    const fn new() -> Self {
        Link {
            next: null_mut(),
            prev: null_mut(),
            _pin: PhantomPinned,
            _t: PhantomData,
        }
    }
}

impl<T> RegistrationInner<T> {
    const fn new(inner: T) -> Self {
        RegistrationInner {
            inner,
            link: Link::new(),
        }
    }
}

impl<T> Registry<T> {
    /// Inserts a registration into the registry.
    /// If the item was previously registered, it is unregistered first.
    pub fn insert<'s: 'a, 'a>(
        self: Pin<&'s Self>,
        cs: CriticalSection,
        registration: Pin<&'a mut Registration<T>>,
    ) {
        unsafe {
            let registration = registration
                .get_unchecked_mut() // SAFETY:  pin projection
                .0
                .get_mut()
                .get_mut_unchecked(); // SAFETY: critical section guarantees exclusive access

            // If the item is already registered, unregister it.
            (*registration).unregister(cs);

            let head = self.get_head(cs);

            // Insert the item at the front of the list.
            (*registration).link.prev = head;
            (*registration).link.next = (*head).next;

            (*(*head).next).prev = registration.cast();
            (*head).next = registration.cast();
        }
    }

    /// Obtains a pointer to the head link, initializing if needed.
    unsafe fn get_head(self: Pin<&Self>, cs: CriticalSection) -> *mut Link<T> {
        // SAFETY: due to the critical section, only one reference to head can be obtained at a
        // at a time.
        // head is pinned, but we do not move it.
        // head may be aliased, but we only access it through an *mut ptr.
        unsafe {
            let head = self.0.borrow(cs).get();
            if (*head).next.is_null() {
                debug_assert!((*head).prev.is_null());
                (*head).next = head;
                (*head).prev = head;
            } else {
                debug_assert!(!(*head).prev.is_null());
            }
            head
        }
    }

    /// Clears the registry, calling a function over each element. Items are visited in the
    /// opposite order they were inserted.
    ///
    /// # Safety
    ///
    /// The provided function is guaranteed exclusive access to the element, *unless* it accesses
    /// the registration containing the element -- for example, by re-adding the element to the
    /// queue and recursively calling `drain`.
    pub fn drain(self: Pin<&Self>, cs: CriticalSection, mut f: impl FnMut(*mut T)) {
        unsafe {
            // SAFETY: due to the critical section, we have exclusive access to head, and the
            // registration it contains. However, `f` can access and modify registrations.

            // In order to maintain consistency, we'll clear the registry before iterating by
            // moving the head of the list to the stack.

            let old_head = self.get_head(cs);
            if (*old_head).next == old_head {
                // If the list is empty, stop.
                debug_assert_eq!((*old_head).prev, old_head);
                return;
            }
            let head = pin!(UnsafePinned::new(Link::new()));
            let head = head.get_mut_pinned();
            (*(*old_head).next).prev = head;
            (*(*old_head).prev).next = head;
            core::ptr::swap(head, old_head);

            while (*head).next != head {
                // Pop an element from the queue.
                let next = (*head).next;
                (*head).next = (*next).next;
                (*(*next).next).prev = head;

                // Mark the element as unregistered.
                (*next).next = null_mut();
                (*next).prev = null_mut();

                f(&raw mut (*next.cast::<RegistrationInner<T>>()).inner);
            }
            debug_assert_eq!((*head).prev, head);
        }
    }

    /// Calls a function over each element in the registry. Items are visited in the opposite order
    /// they were inserted.
    ///
    /// # Safety
    ///
    /// The provided function is guaranteed exclusive access to the element, *unless* it accesses
    /// the registration containing the element -- for example, by recursively calling `for_each`
    ///
    /// Calling this function recursively is sound, but will produce indeterminate results.
    pub fn for_each(self: Pin<&Self>, cs: CriticalSection, mut f: impl FnMut(*mut T)) {
        unsafe {
            // SAFETY: due to the critical section, we have exclusive access to head, and the
            // registration it contains. However, `f` can access and modify registrations.

            // In order to maintain consistency, we'll clear the registry before iterating by
            // moving the head of the list to the stack.

            let old_head = self.get_head(cs);
            if (*old_head).next == old_head {
                // If the list is empty, stop.
                debug_assert_eq!((*old_head).prev, old_head);
                return;
            }

            let head = pin!(UnsafePinned::new(Link::new()));
            let head = head.get_mut_pinned();

            (*head).next = (*old_head).next;
            (*head).prev = (*old_head).prev;

            (*(*head).next).prev = head;
            (*(*head).prev).next = head;
            (*old_head).next = old_head;
            (*old_head).prev = old_head;

            while (*head).next != head {
                // Pop an element from the queue.
                let next = (*head).next;
                (*head).next = (*next).next;
                (*(*next).next).prev = head;

                // Put it back in the registry.
                (*next).prev = (*old_head).prev;
                (*next).next = old_head;

                (*(*old_head).prev).next = next;
                (*old_head).prev = next;

                f(&raw mut (*next.cast::<RegistrationInner<T>>()).inner);
            }
            debug_assert_eq!((*head).prev, head);
        }
    }
}

impl<T> Drop for Registry<T> {
    fn drop(&mut self) {
        critical_section::with(|cs| {
            unsafe {
                // SAFETY: this value is being dropped and will not be moved
                Pin::new_unchecked(self).as_ref().drain(cs, |_| ());
            }
        })
    }
}

impl<T> Registration<T> {
    /// Removes the item from the registry. Does nothing if the item is unregistered.
    pub fn unregister(self: Pin<&mut Self>, cs: CriticalSection) {
        unsafe {
            // SAFETY: We have exclusive access to the registrations.
            let s = UnsafePinned::raw_get_mut(self.0.get());

            (*s).unregister(cs);
        }
    }
}

impl<T> Drop for Registration<T> {
    fn drop(&mut self) {
        critical_section::with(|cs| {
            unsafe {
                // SAFETY: this value is being dropped and will not be moved
                Pin::new_unchecked(self).unregister(cs);
            }
        })
    }
}

impl<T> RegistrationInner<T> {
    /// Removes the item from the registry. Does nothing if the item is unregistered.
    pub fn unregister(&mut self, _s: CriticalSection) {
        unsafe {
            if self.link.next.is_null() {
                debug_assert!(self.link.prev.is_null());
            } else {
                // This item was registered, so unregister it.
                debug_assert!(!self.link.prev.is_null());

                (*self.link.prev).next = self.link.next;
                (*self.link.next).prev = self.link.prev;

                self.link.next = null_mut();
                self.link.prev = null_mut();
            }
        }
    }
}
