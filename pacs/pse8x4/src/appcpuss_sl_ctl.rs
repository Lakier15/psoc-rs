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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:51 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"APPCPUSS Internal slave control registers"]
unsafe impl ::core::marker::Send for super::AppcpussSlCtl {}
unsafe impl ::core::marker::Sync for super::AppcpussSlCtl {}
impl super::AppcpussSlCtl {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Slave control (Clock enables)"]
    #[inline(always)]
    pub const fn sl_ctl(&self) -> &'static crate::common::Reg<self::SlCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SlCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Slave control2 (Reset enables)"]
    #[inline(always)]
    pub const fn sl_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::SlCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SlCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SlCtl_SPEC;
impl crate::sealed::RegSpec for SlCtl_SPEC {
    type DataType = u32;
}

#[doc = "Slave control (Clock enables)"]
pub type SlCtl = crate::RegValueT<SlCtl_SPEC>;

impl SlCtl {
    #[doc = "Slave enable controls. Each bit indicates whether the respective slave is enabled or not.\n0: Disabled\n1: Enabled\nIf the slave is disabled, its clock is gated off (constant \'0\').\nAny access (MMIO AHB access) to slave  when disabled result in AHB error response."]
    #[inline(always)]
    pub fn axidmac0_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SlCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, SlCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "0: AXI DMAC1 disabled\n1: AXI DMAC1 enabled"]
    #[inline(always)]
    pub fn axidmac1_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SlCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, SlCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "0: IPC disabled\n1: IPC enabled"]
    #[inline(always)]
    pub fn ipc_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SlCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, SlCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for SlCtl {
    #[inline(always)]
    fn default() -> SlCtl {
        <crate::RegValueT<SlCtl_SPEC> as RegisterValue<_>>::new(7)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SlCtl2_SPEC;
impl crate::sealed::RegSpec for SlCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Slave control2 (Reset enables)"]
pub type SlCtl2 = crate::RegValueT<SlCtl2_SPEC>;

impl SlCtl2 {
    #[doc = "Slave reset controls. Each bit indicates whether the respective slave reset is enabled or not.\n0: Disabled\n1: Enabled\nIf the slave is under reset enabled state, its clock is gated off (constant \'0\') and its resets are in activated state (rst_n = 0)\nAny access (MMIO AHB access) to slave  when disabled result in AHB error response."]
    #[inline(always)]
    pub fn axidmac0_rst(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SlCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, SlCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "0: AXI DMAC1 reset disabled\n1: AXI DMAC1 reset enabled"]
    #[inline(always)]
    pub fn axidmac1_rst(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SlCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, SlCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "0: IPC reset disabled\n1: IPC reset enabled"]
    #[inline(always)]
    pub fn ipc_rst(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SlCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, SlCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for SlCtl2 {
    #[inline(always)]
    fn default() -> SlCtl2 {
        <crate::RegValueT<SlCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}
