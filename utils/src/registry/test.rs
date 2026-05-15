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

use super::*;

#[test]
fn registry_insert_remove() {
    critical_section::with(|cs| {
        let registry = pin!(Registry::<i32>::new());
        let registry = registry.as_ref();

        let r1 = pin!(Registration::new(1));
        let r3 = pin!(Registration::new(3));
        let r5 = pin!(Registration::new(5));
        {
            let mut r4 = pin!(Registration::new(4));
            {
                let mut r2 = pin!(Registration::new(2));
                registry.insert(cs, r1);
                registry.insert(cs, r2.as_mut());
                registry.insert(cs, r3);
                // drop r2
            }
            registry.insert(cs, r4.as_mut());
            // drop r4
        }
        registry.insert(cs, r5);

        let mut v = Vec::new();
        registry.drain(cs, |p| unsafe { v.push(*p) });
        assert_eq!(v, vec![5, 3, 1]);

        registry.drain(cs, |_| {
            unreachable!("empty registry is empty");
        });
    });
}

#[test]
fn for_each() {
    critical_section::with(|cs| {
        let registry = pin!(Registry::<i32>::new());
        let registry = registry.as_ref();

        registry.for_each(cs, |_p| {
            unreachable!("empty registry is empty");
        });

        let r1 = pin!(Registration::new(1));
        let r2 = pin!(Registration::new(2));
        let r3 = pin!(Registration::new(3));
        registry.insert(cs, r1);
        registry.insert(cs, r2);
        registry.insert(cs, r3);

        let mut v = Vec::new();
        registry.for_each(cs, |p| unsafe {
            v.push(*p);
        });
        assert_eq!(v, vec![3, 2, 1]);
        v.clear();

        registry.for_each(cs, |p| unsafe {
            v.push(*p);
        });
        assert_eq!(v, vec![3, 2, 1]);
    });
}

#[test]
fn recursive() {
    critical_section::with(|cs| {
        let registry = pin!(Registry::<i32>::new());
        let registry = registry.as_ref();

        let mut r1 = pin!(Registration::new(1));
        let mut r2 = pin!(Registration::new(2));
        let r3 = pin!(Registration::new(3));
        registry.insert(cs, r1.as_mut());
        registry.insert(cs, r2.as_mut());
        registry.insert(cs, r3);

        let mut v = Vec::new();
        registry.for_each(cs, |p| {
            unsafe {
                v.push(*p);
            }
            registry.insert(cs, r1.as_mut());

            let r4 = pin!(Registration::new(4));
            registry.insert(cs, r4);

            registry.drain(cs, |p| {
                unsafe {
                    v.push(*p);
                }
                let r5 = pin!(Registration::new(4));
                registry.insert(cs, r5);

                registry.for_each(cs, |p| {
                    unsafe {
                        v.push(*p);
                    }
                    registry.for_each(cs, |p| {
                        unsafe {
                            v.push(*p);
                        }
                        registry.drain(cs, |p| unsafe {
                            registry.insert(cs, r2.as_mut());
                            v.push(*p);
                        })
                    })
                })
            })
        });
    });
}
