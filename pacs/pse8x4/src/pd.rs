/*
(c) (2016-2024), Cypress Semiconductor Corporation (an Infineon company)

    or an affiliate of Cypress Semiconductor Corporation.



    SPDX-License-Identifier: Apache-2.0



    Licensed under the Apache License, Version 2.0 (the "License");

    you may not use this file except in compliance with the License.

    You may obtain a copy of the License at



      http://www.apache.org/licenses/LICENSE-2.0



    Unless required by applicable law or agreed to in writing, software

    distributed under the License is distributed on an "AS IS" BASIS,

    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.

    See the License for the specific language governing permissions and

    limitations under the License.
*/
// Generated from SVD 1.0, with svd2pac 0.7.0 on Tue, 12 May 2026 17:21:49 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"Power Domain Controller"]
unsafe impl ::core::marker::Send for super::Pd {}
unsafe impl ::core::marker::Sync for super::Pd {}
impl super::Pd {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Power Domain Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Active switch weak enable to active switch strong enable delay"]
    #[inline(always)]
    pub const fn pwr_up_delay(
        &self,
    ) -> &'static crate::common::Reg<self::PwrUpDelay_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrUpDelay_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl_SPEC;
impl crate::sealed::RegSpec for Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Power Domain Control"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "Activates bleed feature for the controlled power domain"]
    #[inline(always)]
    pub fn bleed_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrUpDelay_SPEC;
impl crate::sealed::RegSpec for PwrUpDelay_SPEC {
    type DataType = u32;
}

#[doc = "Active switch weak enable to active switch strong enable delay"]
pub type PwrUpDelay = crate::RegValueT<PwrUpDelay_SPEC>;

impl PwrUpDelay {
    #[doc = "Load value for counter running on clk_pwr (10MHz) providing the timing from weak ACTIVE switch enable to strong ACTIVE switch enable. Default is 5 for ~500ns"]
    #[inline(always)]
    pub fn count_load(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, PwrUpDelay_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,PwrUpDelay_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Load value for counter running on clk_pwr (10MHz) providing the timing from weak MEM switch enable to strong MEM switch enable. Default is 5 for ~500ns"]
    #[inline(always)]
    pub fn mem_count_load(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, PwrUpDelay_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,PwrUpDelay_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrUpDelay {
    #[inline(always)]
    fn default() -> PwrUpDelay {
        <crate::RegValueT<PwrUpDelay_SPEC> as RegisterValue<_>>::new(5)
    }
}
