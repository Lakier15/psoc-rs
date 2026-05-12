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
#[doc = r"N/A"]
unsafe impl ::core::marker::Send for super::Mxnnlite20 {}
unsafe impl ::core::marker::Sync for super::Mxnnlite20 {}
impl super::Mxnnlite20 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn weightstreamerbaseaddr(
        &self,
    ) -> &'static crate::common::Reg<self::Weightstreamerbaseaddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Weightstreamerbaseaddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn weightstreameroffset(
        &self,
    ) -> &'static crate::common::Reg<self::Weightstreameroffset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Weightstreameroffset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn weightstreamerkernelchanneltimesheighttimeswidth(
        &self,
    ) -> &'static crate::common::Reg<
        self::Weightstreamerkernelchanneltimesheighttimeswidth_SPEC,
        crate::common::RW,
    > {
        unsafe {
            crate::common::Reg::<
                self::Weightstreamerkernelchanneltimesheighttimeswidth_SPEC,
                crate::common::RW,
            >::from_ptr(self._svd2pac_as_ptr().add(12usize))
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerchannel(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerchannel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerchannel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerbaseaddr(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerbaseaddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerbaseaddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreameroffset(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreameroffset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreameroffset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerkernelchanneltimeswidth(
        &self,
    ) -> &'static crate::common::Reg<
        self::Activationstreamerkernelchanneltimeswidth_SPEC,
        crate::common::RW,
    > {
        unsafe {
            crate::common::Reg::<
                self::Activationstreamerkernelchanneltimeswidth_SPEC,
                crate::common::RW,
            >::from_ptr(self._svd2pac_as_ptr().add(28usize))
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerkernelheight(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerkernelheight_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::Activationstreamerkernelheight_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(32usize))
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerrepeats(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerrepeats_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerrepeats_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerstartcol(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerstartcol_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerstartcol_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerstartrow(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerstartrow_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerstartrow_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerchanneltimeswidth(
        &self,
    ) -> &'static crate::common::Reg<
        self::Activationstreamerchanneltimeswidth_SPEC,
        crate::common::RW,
    > {
        unsafe {
            crate::common::Reg::<self::Activationstreamerchanneltimeswidth_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(48usize))
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerheight(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerheight_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerheight_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamerpadding(
        &self,
    ) -> &'static crate::common::Reg<self::Activationstreamerpadding_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Activationstreamerpadding_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn activationstreamersparsitymapbaseaddr(
        &self,
    ) -> &'static crate::common::Reg<
        self::Activationstreamersparsitymapbaseaddr_SPEC,
        crate::common::RW,
    > {
        unsafe {
            crate::common::Reg::<self::Activationstreamersparsitymapbaseaddr_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(60usize))
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn outstreamerbaseaddr(
        &self,
    ) -> &'static crate::common::Reg<self::Outstreamerbaseaddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Outstreamerbaseaddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn outstreameroutputoffset(
        &self,
    ) -> &'static crate::common::Reg<self::Outstreameroutputoffset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Outstreameroutputoffset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn outstreamerclipping(
        &self,
    ) -> &'static crate::common::Reg<self::Outstreamerclipping_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Outstreamerclipping_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn interpolationlutdata0(
        &self,
    ) -> &'static crate::common::Reg<self::Interpolationlutdata0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Interpolationlutdata0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn interpolationlutdata1(
        &self,
    ) -> &'static crate::common::Reg<self::Interpolationlutdata1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Interpolationlutdata1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn biasbaseaddr(
        &self,
    ) -> &'static crate::common::Reg<self::Biasbaseaddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Biasbaseaddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn scalingfactorbaseaddr(
        &self,
    ) -> &'static crate::common::Reg<self::Scalingfactorbaseaddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Scalingfactorbaseaddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Memory address, which stores the number of the non-zero weights"]
    #[inline(always)]
    pub const fn nonzeroweightspointer(
        &self,
    ) -> &'static crate::common::Reg<self::Nonzeroweightspointer_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Nonzeroweightspointer_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(92usize),
            )
        }
    }

    #[doc = "Floating point value (IEEE-754 single precision) which scales the activation/weight input"]
    #[inline(always)]
    pub const fn inputrescalingfactor(
        &self,
    ) -> &'static crate::common::Reg<self::Inputrescalingfactor_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Inputrescalingfactor_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "Unsigned number of output channels for depthwise operations"]
    #[inline(always)]
    pub const fn outputchannels(
        &self,
    ) -> &'static crate::common::Reg<self::Outputchannels_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Outputchannels_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "Output width for one layer"]
    #[inline(always)]
    pub const fn outputwidth(
        &self,
    ) -> &'static crate::common::Reg<self::Outputwidth_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Outputwidth_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "Output height for one layer"]
    #[inline(always)]
    pub const fn outputheight(
        &self,
    ) -> &'static crate::common::Reg<self::Outputheight_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Outputheight_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "Stride control register"]
    #[inline(always)]
    pub const fn stride(
        &self,
    ) -> &'static crate::common::Reg<self::Stride_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Stride_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "Configure layer pattern, activation functions, activation size, and weight size (only for DSP algorithms)"]
    #[inline(always)]
    pub const fn nnlayer_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::NnlayerCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::NnlayerCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(116usize),
            )
        }
    }

    #[doc = "Interrupt cause and clear register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<self::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(120usize),
            )
        }
    }

    #[doc = "Interrupt mask register. A co-located interrupt cause bit will only cause an interrupt when its mask bit is 1"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(124usize),
            )
        }
    }

    #[doc = "Trigger mask register. Calculation done for one layer triggers DataWire when its mask bit is 1"]
    #[inline(always)]
    pub const fn trig_mask(
        &self,
    ) -> &'static crate::common::Reg<self::TrigMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrigMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Command register"]
    #[inline(always)]
    pub const fn cmd(&self) -> &'static crate::common::Reg<self::Cmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Set INTR_XXX register by software for debug purpose"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
            )
        }
    }

    #[doc = "Virtual register for generating the interrupt signal to MCU. It is the logical AND of the INTR_XXX and INTR_MASK_XXX register"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(140usize),
            )
        }
    }

    #[doc = "Status register"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(144usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Weightstreamerbaseaddr_SPEC;
impl crate::sealed::RegSpec for Weightstreamerbaseaddr_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Weightstreamerbaseaddr = crate::RegValueT<Weightstreamerbaseaddr_SPEC>;

impl Weightstreamerbaseaddr {
    #[doc = "Byte addresses, defines the address of the first dataset (first row, first col)  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn weightstreamerbaseaddr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Weightstreamerbaseaddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Weightstreamerbaseaddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Weightstreamerbaseaddr {
    #[inline(always)]
    fn default() -> Weightstreamerbaseaddr {
        <crate::RegValueT<Weightstreamerbaseaddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Weightstreameroffset_SPEC;
impl crate::sealed::RegSpec for Weightstreameroffset_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Weightstreameroffset = crate::RegValueT<Weightstreameroffset_SPEC>;

impl Weightstreameroffset {
    #[doc = "Signed offset added to every weight   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn weightstreameroffset(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Weightstreameroffset_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Weightstreameroffset_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Weightstreameroffset {
    #[inline(always)]
    fn default() -> Weightstreameroffset {
        <crate::RegValueT<Weightstreameroffset_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Weightstreamerkernelchanneltimesheighttimeswidth_SPEC;
impl crate::sealed::RegSpec for Weightstreamerkernelchanneltimesheighttimeswidth_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Weightstreamerkernelchanneltimesheighttimeswidth =
    crate::RegValueT<Weightstreamerkernelchanneltimesheighttimeswidth_SPEC>;

impl Weightstreamerkernelchanneltimesheighttimeswidth {
    #[doc = "Unsigned total number of kernel elements, disables Streamer, when last element reached. FSM updates this register as the number of nonzeroweights when sparsity is enabled, data is valid from bias streamer   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn weightstreamerkernelchanneltimesheighttimeswidth(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        Weightstreamerkernelchanneltimesheighttimeswidth_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            Weightstreamerkernelchanneltimesheighttimeswidth_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Weightstreamerkernelchanneltimesheighttimeswidth {
    #[inline(always)]
    fn default() -> Weightstreamerkernelchanneltimesheighttimeswidth {
        <crate::RegValueT<Weightstreamerkernelchanneltimesheighttimeswidth_SPEC> as RegisterValue<
            _,
        >>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerchannel_SPEC;
impl crate::sealed::RegSpec for Activationstreamerchannel_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerchannel = crate::RegValueT<Activationstreamerchannel_SPEC>;

impl Activationstreamerchannel {
    #[doc = "Unsigned number of elements in activation map per channel  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerchannel(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerchannel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerchannel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerchannel {
    #[inline(always)]
    fn default() -> Activationstreamerchannel {
        <crate::RegValueT<Activationstreamerchannel_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerbaseaddr_SPEC;
impl crate::sealed::RegSpec for Activationstreamerbaseaddr_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerbaseaddr = crate::RegValueT<Activationstreamerbaseaddr_SPEC>;

impl Activationstreamerbaseaddr {
    #[doc = "Byte addresses, defines the address of the first dataset (first row, first col)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerbaseaddr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerbaseaddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerbaseaddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerbaseaddr {
    #[inline(always)]
    fn default() -> Activationstreamerbaseaddr {
        <crate::RegValueT<Activationstreamerbaseaddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreameroffset_SPEC;
impl crate::sealed::RegSpec for Activationstreameroffset_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreameroffset = crate::RegValueT<Activationstreameroffset_SPEC>;

impl Activationstreameroffset {
    #[doc = "9-bit or 17-bit signed offset added to fetch data   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreameroffset(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Activationstreameroffset_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Activationstreameroffset_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreameroffset {
    #[inline(always)]
    fn default() -> Activationstreameroffset {
        <crate::RegValueT<Activationstreameroffset_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerkernelchanneltimeswidth_SPEC;
impl crate::sealed::RegSpec for Activationstreamerkernelchanneltimeswidth_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerkernelchanneltimeswidth =
    crate::RegValueT<Activationstreamerkernelchanneltimeswidth_SPEC>;

impl Activationstreamerkernelchanneltimeswidth {
    #[doc = "Kernel channel times width (input assumed to be 2D row-minor or row/channel minor memory layout)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerkernelchanneltimeswidth(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerkernelchanneltimeswidth_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerkernelchanneltimeswidth_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerkernelchanneltimeswidth {
    #[inline(always)]
    fn default() -> Activationstreamerkernelchanneltimeswidth {
        <crate::RegValueT<Activationstreamerkernelchanneltimeswidth_SPEC> as RegisterValue<_>>::new(
            0,
        )
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerkernelheight_SPEC;
impl crate::sealed::RegSpec for Activationstreamerkernelheight_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerkernelheight = crate::RegValueT<Activationstreamerkernelheight_SPEC>;

impl Activationstreamerkernelheight {
    #[doc = "Kernel height (input assumed to be 2D row-minor or row/channel minor memory layout)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerkernelheight(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerkernelheight_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerkernelheight_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerkernelheight {
    #[inline(always)]
    fn default() -> Activationstreamerkernelheight {
        <crate::RegValueT<Activationstreamerkernelheight_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerrepeats_SPEC;
impl crate::sealed::RegSpec for Activationstreamerrepeats_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerrepeats = crate::RegValueT<Activationstreamerrepeats_SPEC>;

impl Activationstreamerrepeats {
    #[doc = "Numer of repeated fetches of kernel footprint in memory ( 1 will fetch once, 0 is invalid input)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerrepeats(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerrepeats_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerrepeats_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerrepeats {
    #[inline(always)]
    fn default() -> Activationstreamerrepeats {
        <crate::RegValueT<Activationstreamerrepeats_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerstartcol_SPEC;
impl crate::sealed::RegSpec for Activationstreamerstartcol_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerstartcol = crate::RegValueT<Activationstreamerstartcol_SPEC>;

impl Activationstreamerstartcol {
    #[doc = "Signed start column to move kernel window over the activation map (col=0 & row=0 hits baseaddr)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerstartcol(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerstartcol_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerstartcol_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerstartcol {
    #[inline(always)]
    fn default() -> Activationstreamerstartcol {
        <crate::RegValueT<Activationstreamerstartcol_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerstartrow_SPEC;
impl crate::sealed::RegSpec for Activationstreamerstartrow_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerstartrow = crate::RegValueT<Activationstreamerstartrow_SPEC>;

impl Activationstreamerstartrow {
    #[doc = "Signed start row to move kernel window over the activation map (col=0 & row=0 hits baseaddr)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerstartrow(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerstartrow_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerstartrow_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerstartrow {
    #[inline(always)]
    fn default() -> Activationstreamerstartrow {
        <crate::RegValueT<Activationstreamerstartrow_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerchanneltimeswidth_SPEC;
impl crate::sealed::RegSpec for Activationstreamerchanneltimeswidth_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerchanneltimeswidth =
    crate::RegValueT<Activationstreamerchanneltimeswidth_SPEC>;

impl Activationstreamerchanneltimeswidth {
    #[doc = "Unsigned number of elements in activation map per channel * width   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerchanneltimeswidth(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerchanneltimeswidth_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerchanneltimeswidth_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerchanneltimeswidth {
    #[inline(always)]
    fn default() -> Activationstreamerchanneltimeswidth {
        <crate::RegValueT<Activationstreamerchanneltimeswidth_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerheight_SPEC;
impl crate::sealed::RegSpec for Activationstreamerheight_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerheight = crate::RegValueT<Activationstreamerheight_SPEC>;

impl Activationstreamerheight {
    #[doc = "Unsigned number of elements in height in activation map till end of loop   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerheight(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Activationstreamerheight_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Activationstreamerheight_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerheight {
    #[inline(always)]
    fn default() -> Activationstreamerheight {
        <crate::RegValueT<Activationstreamerheight_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamerpadding_SPEC;
impl crate::sealed::RegSpec for Activationstreamerpadding_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamerpadding = crate::RegValueT<Activationstreamerpadding_SPEC>;

impl Activationstreamerpadding {
    #[doc = "Defines signed values out of activation map   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamerpadvalue(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Activationstreamerpadding_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Activationstreamerpadding_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamerpadding {
    #[inline(always)]
    fn default() -> Activationstreamerpadding {
        <crate::RegValueT<Activationstreamerpadding_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Activationstreamersparsitymapbaseaddr_SPEC;
impl crate::sealed::RegSpec for Activationstreamersparsitymapbaseaddr_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Activationstreamersparsitymapbaseaddr =
    crate::RegValueT<Activationstreamersparsitymapbaseaddr_SPEC>;

impl Activationstreamersparsitymapbaseaddr {
    #[doc = "Byte addresses, defines the address of start of sparsity bit(map) for sparse footprint fetch   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn activationstreamersparsitymapbaseaddr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Activationstreamersparsitymapbaseaddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Activationstreamersparsitymapbaseaddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Activationstreamersparsitymapbaseaddr {
    #[inline(always)]
    fn default() -> Activationstreamersparsitymapbaseaddr {
        <crate::RegValueT<Activationstreamersparsitymapbaseaddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outstreamerbaseaddr_SPEC;
impl crate::sealed::RegSpec for Outstreamerbaseaddr_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Outstreamerbaseaddr = crate::RegValueT<Outstreamerbaseaddr_SPEC>;

impl Outstreamerbaseaddr {
    #[doc = "Byte addresses, defines the address of the first dataset (first row, first col)   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outstreamerbaseaddr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Outstreamerbaseaddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Outstreamerbaseaddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Outstreamerbaseaddr {
    #[inline(always)]
    fn default() -> Outstreamerbaseaddr {
        <crate::RegValueT<Outstreamerbaseaddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outstreameroutputoffset_SPEC;
impl crate::sealed::RegSpec for Outstreameroutputoffset_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Outstreameroutputoffset = crate::RegValueT<Outstreameroutputoffset_SPEC>;

impl Outstreameroutputoffset {
    #[doc = "Signed offset added to the output activation. The outstreamer supports 8-bit output neuron. The configuration range is \\[-256, 255\\]    programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outstreameroutputoffset(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Outstreameroutputoffset_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Outstreameroutputoffset_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Outstreameroutputoffset {
    #[inline(always)]
    fn default() -> Outstreameroutputoffset {
        <crate::RegValueT<Outstreameroutputoffset_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outstreamerclipping_SPEC;
impl crate::sealed::RegSpec for Outstreamerclipping_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Outstreamerclipping = crate::RegValueT<Outstreamerclipping_SPEC>;

impl Outstreamerclipping {
    #[doc = "The minimum value (signed) to clip to \\[Default is 0x8000\\] programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outstreamerclippingvaluemin(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Outstreamerclipping_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Outstreamerclipping_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "The maximum value (signed) to clip to, \\[Default is 0x7FFF\\] programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outstreamerclippingvaluemax(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Outstreamerclipping_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Outstreamerclipping_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Outstreamerclipping {
    #[inline(always)]
    fn default() -> Outstreamerclipping {
        <crate::RegValueT<Outstreamerclipping_SPEC> as RegisterValue<_>>::new(2147450880)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Interpolationlutdata0_SPEC;
impl crate::sealed::RegSpec for Interpolationlutdata0_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Interpolationlutdata0 = crate::RegValueT<Interpolationlutdata0_SPEC>;

impl Interpolationlutdata0 {
    #[doc = "Scales the output of activation function by scaling factor a IEEE-754 single precision value \\[Default is set to 0x3f800000 -> 1.0\\] (multi-purpose output post-scaling factor. note: used only for positive outputs in piece-wise linear activation function). Name is kept from mxnnlite.1, the register has nothing to do with LUT. programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn interpolationlutdata0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Interpolationlutdata0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Interpolationlutdata0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Interpolationlutdata0 {
    #[inline(always)]
    fn default() -> Interpolationlutdata0 {
        <crate::RegValueT<Interpolationlutdata0_SPEC> as RegisterValue<_>>::new(1065353216)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Interpolationlutdata1_SPEC;
impl crate::sealed::RegSpec for Interpolationlutdata1_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Interpolationlutdata1 = crate::RegValueT<Interpolationlutdata1_SPEC>;

impl Interpolationlutdata1 {
    #[doc = "Scales the output of activation function by scaling factor a IEEE-754 single precision value \\[Default is set to 0x3f800000 -> 1.0\\] (used only for scaling negative outputs, only needed for piece-wise linear activation function). Name is kept from mxnnlite.1, the register has nothing to do with LUT.  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn interpolationlutdata1(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Interpolationlutdata1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Interpolationlutdata1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Interpolationlutdata1 {
    #[inline(always)]
    fn default() -> Interpolationlutdata1 {
        <crate::RegValueT<Interpolationlutdata1_SPEC> as RegisterValue<_>>::new(1065353216)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Biasbaseaddr_SPEC;
impl crate::sealed::RegSpec for Biasbaseaddr_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Biasbaseaddr = crate::RegValueT<Biasbaseaddr_SPEC>;

impl Biasbaseaddr {
    #[doc = "Word aligned addresses, defines the address of the bias. Bias is 32 bits.   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn biasbaseaddr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Biasbaseaddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Biasbaseaddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Biasbaseaddr {
    #[inline(always)]
    fn default() -> Biasbaseaddr {
        <crate::RegValueT<Biasbaseaddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scalingfactorbaseaddr_SPEC;
impl crate::sealed::RegSpec for Scalingfactorbaseaddr_SPEC {
    type DataType = u32;
}

#[doc = "N/A"]
pub type Scalingfactorbaseaddr = crate::RegValueT<Scalingfactorbaseaddr_SPEC>;

impl Scalingfactorbaseaddr {
    #[doc = "Word aligned addresses, defines the address of the scaling factor. Scaling factor is 32 bits.   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn scalingfactorbaseaddr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Scalingfactorbaseaddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Scalingfactorbaseaddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Scalingfactorbaseaddr {
    #[inline(always)]
    fn default() -> Scalingfactorbaseaddr {
        <crate::RegValueT<Scalingfactorbaseaddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Nonzeroweightspointer_SPEC;
impl crate::sealed::RegSpec for Nonzeroweightspointer_SPEC {
    type DataType = u32;
}

#[doc = "Memory address, which stores the number of the non-zero weights"]
pub type Nonzeroweightspointer = crate::RegValueT<Nonzeroweightspointer_SPEC>;

impl Nonzeroweightspointer {
    #[doc = "Memory address, which stores the number of the non-zero weights. It is half-word aligned. The non-zero weights size is 16 bits.   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn nonzeroweightspointer(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Nonzeroweightspointer_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Nonzeroweightspointer_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Nonzeroweightspointer {
    #[inline(always)]
    fn default() -> Nonzeroweightspointer {
        <crate::RegValueT<Nonzeroweightspointer_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inputrescalingfactor_SPEC;
impl crate::sealed::RegSpec for Inputrescalingfactor_SPEC {
    type DataType = u32;
}

#[doc = "Floating point value (IEEE-754 single precision) which scales the activation/weight input"]
pub type Inputrescalingfactor = crate::RegValueT<Inputrescalingfactor_SPEC>;

impl Inputrescalingfactor {
    #[doc = "Floating point value (IEEE-754 single precision) which scales the activation/weight input (when NNLAYER_CTL.INPUT_RESCALE configured) Default value: 0x3f800000 (1.0).   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn inputrescalingfactor(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Inputrescalingfactor_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Inputrescalingfactor_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Inputrescalingfactor {
    #[inline(always)]
    fn default() -> Inputrescalingfactor {
        <crate::RegValueT<Inputrescalingfactor_SPEC> as RegisterValue<_>>::new(1065353216)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outputchannels_SPEC;
impl crate::sealed::RegSpec for Outputchannels_SPEC {
    type DataType = u32;
}

#[doc = "Unsigned number of output channels for depthwise operations"]
pub type Outputchannels = crate::RegValueT<Outputchannels_SPEC>;

impl Outputchannels {
    #[doc = "Unsigned number of output channels for depthwise operations  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outputchannels(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Outputchannels_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Outputchannels_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Outputchannels {
    #[inline(always)]
    fn default() -> Outputchannels {
        <crate::RegValueT<Outputchannels_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outputwidth_SPEC;
impl crate::sealed::RegSpec for Outputwidth_SPEC {
    type DataType = u32;
}

#[doc = "Output width for one layer"]
pub type Outputwidth = crate::RegValueT<Outputwidth_SPEC>;

impl Outputwidth {
    #[doc = "Output width for one layer   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outputwidth(
        self,
    ) -> crate::common::RegisterField<0, 0x1ffff, 1, 0, u32, u32, Outputwidth_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Outputwidth_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Outputwidth {
    #[inline(always)]
    fn default() -> Outputwidth {
        <crate::RegValueT<Outputwidth_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outputheight_SPEC;
impl crate::sealed::RegSpec for Outputheight_SPEC {
    type DataType = u32;
}

#[doc = "Output height for one layer"]
pub type Outputheight = crate::RegValueT<Outputheight_SPEC>;

impl Outputheight {
    #[doc = "Output height for one layer   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn outputheight(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1ffff,
        1,
        0,
        u32,
        u32,
        Outputheight_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1ffff,
            1,
            0,
            u32,
            u32,
            Outputheight_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Outputheight {
    #[inline(always)]
    fn default() -> Outputheight {
        <crate::RegValueT<Outputheight_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stride_SPEC;
impl crate::sealed::RegSpec for Stride_SPEC {
    type DataType = u32;
}

#[doc = "Stride control register"]
pub type Stride = crate::RegValueT<Stride_SPEC>;

impl Stride {
    #[doc = "Stride on channel times columns.    programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn stridechanneltimescolumn(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Stride_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Stride_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Stride between rows.   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn striderow(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Stride_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,Stride_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Stride {
    #[inline(always)]
    fn default() -> Stride {
        <crate::RegValueT<Stride_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct NnlayerCtl_SPEC;
impl crate::sealed::RegSpec for NnlayerCtl_SPEC {
    type DataType = u32;
}

#[doc = "Configure layer pattern, activation functions, activation size, and weight size (only for DSP algorithms)"]
pub type NnlayerCtl = crate::RegValueT<NnlayerCtl_SPEC>;

impl NnlayerCtl {
    #[doc = "Rescales the activation or weights by the configured rescaling factor. 0: No Rescaling, 1: Rescale Weights, 2: Rescale Activation. This field is programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn input_rescale(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects the type of arithmetic/relational operation. 0: No Operation, 1: Multiply&Accumulate, 2: Add&Accumulate, 3: Subtract(Act-Wgt)&Accumulate, 4: Subtract(Wgt-Act)&Accumulate, 5: Sum Activation, 6: Minimum Activation, 7: Maximum Activation, 8: Sum Activation-32 (Special 32-bit inputs, i.e. shifted versions of 16-bit inputs). This field is programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn optype(
        self,
    ) -> crate::common::RegisterField<7, 0xf, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<7,0xf,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects the type of activation function. 0: No function applied, 1: Sigmoid, 2: Tanh, 3: Piece-Wise Linear, 4: Negative power of 2 (i.e. 2^-x, output format: Q1.31), 5: Reciprocal. This field is programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn acttype(
        self,
    ) -> crate::common::RegisterField<11, 0x7, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<11,0x7,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Determines the data fetching pattern in activation and weight streamers. 0: DW-striped channel activation & weights, 1: Channel-minor activation & weights, 2: DW-striped channel activation only, 3: Channel-minor activation only. This field is programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn fetch_mode(
        self,
    ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<14,0x3,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Repeat weights after WeightStreamerKernelChannelTimesHeightTimesWidth fetches. 0: no weight repeating, 1: weight repeating. This field is programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn repeat_weights(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Scaling factor control. 0: No scaling, 1: per-tensor, 2: per-axis, 3: per-row. This field is programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn scalefactor_ctl(
        self,
    ) -> crate::common::RegisterField<17, 0x3, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<17,0x3,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Select input size. Value 0: 8 bits, value 1: 16 bits   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn input_size_ctl(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Select output size. Value 0: 8 bits, value 1: 16 bits, value 2: 32 bits.  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn output_size_ctl(
        self,
    ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0x3,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Select weight size (set only for DSP algorithms). Value 0: 8 bits, value 1: 16 bits   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn weight_size_ctl(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable bias fetching from the memory.  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn bias_en(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable sparse footprint fetch - fetch only footprint values for which corresponding sparsity bitmap bit is set (left-to-right, top-bottom order).     programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn sparse_en(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable output writing in chunks. Chunk length and chunk stride is defined in OutstreamerChunk register. This field is not functional in mxnnlite.2 (programming it will not have any effect). programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn chunk_en(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable 16-bit (Q1.15) real input FFT. Value 0: Disable, Value 1: Enable.     programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn fft_en(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, NnlayerCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Length of weight prefetches (each 128-bits). Value 0: 1x128 prefetch, Value 1: 2x128 prefetches, Value 2: 3x128 prefetches, Value 3: 4x128 prefetches. Default value : 3.     programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn wprefetch_len(
        self,
    ) -> crate::common::RegisterField<27, 0x3, 1, 0, u8, u8, NnlayerCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<27,0x3,1,0,u8,u8,NnlayerCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for NnlayerCtl {
    #[inline(always)]
    fn default() -> NnlayerCtl {
        <crate::RegValueT<NnlayerCtl_SPEC> as RegisterValue<_>>::new(411041792)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intr_SPEC;
impl crate::sealed::RegSpec for Intr_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt cause and clear register"]
pub type Intr = crate::RegValueT<Intr_SPEC>;

impl Intr {
    #[doc = "Once accelerator calculation for one layer is done, interrupt is caused   programmable:configurable only when IP is enabled by SL_CTL bit. Clear the interrupt cause bit. Same programmable for other bitfields"]
    #[inline(always)]
    pub fn intr_done(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Accessing sparsity from memory causes error"]
    #[inline(always)]
    pub fn intr_mem_err_sparsity(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Accessing activation from memory causes error"]
    #[inline(always)]
    pub fn intr_mem_err_activationstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Accessing weight from memory causes error"]
    #[inline(always)]
    pub fn intr_mem_err_weightstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Accessing bias from memory causes error"]
    #[inline(always)]
    pub fn intr_mem_err_biasstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Writing output to memory causes error"]
    #[inline(always)]
    pub fn intr_mem_err_outputstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Accumulation saturation causes interrupt"]
    #[inline(always)]
    pub fn intr_accumulation_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Scaling factor exponent saturation (input rescaler) causes interrupt"]
    #[inline(always)]
    pub fn intr_input_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Scaling factor exponent saturation (output prerescaler) causes interrupt"]
    #[inline(always)]
    pub fn intr_output_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Scaling factor exponent saturation (output postscaler) causes interrupt"]
    #[inline(always)]
    pub fn intr_output_postscale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Intr {
    #[inline(always)]
    fn default() -> Intr {
        <crate::RegValueT<Intr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMask_SPEC;
impl crate::sealed::RegSpec for IntrMask_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt mask register. A co-located interrupt cause bit will only cause an interrupt when its mask bit is 1"]
pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

impl IntrMask {
    #[doc = "Mask bit for calculation done for one layer to cause interrupt  programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior. Same programmable for other bitfields"]
    #[inline(always)]
    pub fn intr_mask_done(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for accessing sparsity error"]
    #[inline(always)]
    pub fn intr_mask_mem_err_sparsity(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for accessing activation error"]
    #[inline(always)]
    pub fn intr_mask_mem_err_activationstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for accessing weight error"]
    #[inline(always)]
    pub fn intr_mask_mem_err_weightstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for accessing bias error"]
    #[inline(always)]
    pub fn intr_mask_mem_err_biasstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for writing output error"]
    #[inline(always)]
    pub fn intr_mask_mem_err_outputstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for accumulation saturation interrupt"]
    #[inline(always)]
    pub fn intr_mask_accumulation_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for scaling factor saturation (input rescaler) interrupt"]
    #[inline(always)]
    pub fn intr_mask_input_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for scaling factor saturation (output prescaler) interrupt"]
    #[inline(always)]
    pub fn intr_mask_output_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for scaling factor saturation (output postscaler) interrupt"]
    #[inline(always)]
    pub fn intr_mask_output_postscale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrMask {
    #[inline(always)]
    fn default() -> IntrMask {
        <crate::RegValueT<IntrMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrigMask_SPEC;
impl crate::sealed::RegSpec for TrigMask_SPEC {
    type DataType = u32;
}

#[doc = "Trigger mask register. Calculation done for one layer triggers DataWire when its mask bit is 1"]
pub type TrigMask = crate::RegValueT<TrigMask_SPEC>;

impl TrigMask {
    #[doc = "Mask bit for calculation done for one layer to trigger DataWire   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn trig_mask_done(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrigMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrigMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrigMask {
    #[inline(always)]
    fn default() -> TrigMask {
        <crate::RegValueT<TrigMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd_SPEC;
impl crate::sealed::RegSpec for Cmd_SPEC {
    type DataType = u32;
}

#[doc = "Command register"]
pub type Cmd = crate::RegValueT<Cmd_SPEC>;

impl Cmd {
    #[doc = "Generate start pulse for the accelerator   programmable:configurable only when IP is enabled by SL_CTL bit. Do not update while a layer computation is active (BUSY_STATUS=\'1\')! Updating during BUSY_STATUS=\'1\' will cause unpredictable behavior."]
    #[inline(always)]
    pub fn start_cmd(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set abort to reset all the registers   programmable:configurable only when IP is enabled by SL_CTL bit."]
    #[inline(always)]
    pub fn abort_cmd(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cmd {
    #[inline(always)]
    fn default() -> Cmd {
        <crate::RegValueT<Cmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSet_SPEC;
impl crate::sealed::RegSpec for IntrSet_SPEC {
    type DataType = u32;
}

#[doc = "Set INTR_XXX register by software for debug purpose"]
pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

impl IntrSet {
    #[doc = "Set calculation done for one layer    programmable:configurable only when IP is enabled by SL_CTL bit. Provides the capability to set a specific interrupt cause bit in INTR_XXX for debug purposes. Same programmable for other bitfields"]
    #[inline(always)]
    pub fn intr_set_done(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set accessing sparsity error"]
    #[inline(always)]
    pub fn intr_set_mem_err_sparsity(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set accessing activation error"]
    #[inline(always)]
    pub fn intr_set_mem_err_activationstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set accessing weight error"]
    #[inline(always)]
    pub fn intr_set_mem_err_weightstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set accessing bias error"]
    #[inline(always)]
    pub fn intr_set_mem_err_biasstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set writing output error"]
    #[inline(always)]
    pub fn intr_set_mem_err_outputstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set accumulation saturation interrupt"]
    #[inline(always)]
    pub fn intr_set_accumulation_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set scaling factor saturation (input rescaler) interrupt"]
    #[inline(always)]
    pub fn intr_set_input_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set scaling factor saturation (output prerescaler) interrupt"]
    #[inline(always)]
    pub fn intr_set_output_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Set scaling factor saturation (output postscaler) interrupt"]
    #[inline(always)]
    pub fn intr_set_output_postscale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrSet {
    #[inline(always)]
    fn default() -> IntrSet {
        <crate::RegValueT<IntrSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMasked_SPEC;
impl crate::sealed::RegSpec for IntrMasked_SPEC {
    type DataType = u32;
}

#[doc = "Virtual register for generating the interrupt signal to MCU. It is the logical AND of the INTR_XXX and INTR_MASK_XXX register"]
pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

impl IntrMasked {
    #[doc = "Masked interrupt for calculation done for one layer"]
    #[inline(always)]
    pub fn intr_masked_done(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for accessing sparsity error"]
    #[inline(always)]
    pub fn intr_masked_mem_err_sparsity(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for accessing activation error"]
    #[inline(always)]
    pub fn intr_masked_mem_err_activationstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for accessing weight error"]
    #[inline(always)]
    pub fn intr_masked_mem_err_weightstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for accessing bias error"]
    #[inline(always)]
    pub fn intr_masked_mem_err_biasstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for writing output error"]
    #[inline(always)]
    pub fn intr_masked_mem_err_outputstreamer(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for accumulation saturation"]
    #[inline(always)]
    pub fn intr_masked_accumulation_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for scaling factor (input rescaler) saturation"]
    #[inline(always)]
    pub fn intr_masked_input_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for scaling factor (output prescaler) saturation"]
    #[inline(always)]
    pub fn intr_masked_output_prescale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Masked interrupt for scaling factor (output postscaler) saturation"]
    #[inline(always)]
    pub fn intr_masked_output_postscale_saturation(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMasked {
    #[inline(always)]
    fn default() -> IntrMasked {
        <crate::RegValueT<IntrMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Status register"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Indicate IP is processing. Will be high after writing START_CMD=\'1\' until layer computation is complete or abort process is complete."]
    #[inline(always)]
    pub fn busy_status(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates when last element of repeated fetch delivered"]
    #[inline(always)]
    pub fn activationstreamerdone(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Status {
    #[inline(always)]
    fn default() -> Status {
        <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
    }
}
