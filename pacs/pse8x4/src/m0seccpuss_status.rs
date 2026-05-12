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
#[doc = r"Cortex-M0+ Secured CPU subsystem"]
unsafe impl ::core::marker::Send for super::M0SeccpussStatus {}
unsafe impl ::core::marker::Sync for super::M0SeccpussStatus {}
impl super::M0SeccpussStatus {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "IP Version"]
    #[inline(always)]
    pub const fn version(
        &self,
    ) -> &'static crate::common::Reg<self::Version_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Version_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Version_SPEC;
impl crate::sealed::RegSpec for Version_SPEC {
    type DataType = u32;
}

#[doc = "IP Version"]
pub type Version = crate::RegValueT<Version_SPEC>;

impl Version {
    #[doc = "IP Minor Revision Number\nLocal parameter M0SEC_VERSION\\[7:0\\]"]
    #[inline(always)]
    pub fn minor(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Version_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Version_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "IP Major Revision Number\nLocal parameter M0SEC_VERSION\\[15:8\\]"]
    #[inline(always)]
    pub fn major(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Version_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Version_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Version {
    #[inline(always)]
    fn default() -> Version {
        <crate::RegValueT<Version_SPEC> as RegisterValue<_>>::new(0)
    }
}
