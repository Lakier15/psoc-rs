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
unsafe impl ::core::marker::Send for super::Gfxss {}
unsafe impl ::core::marker::Sync for super::Gfxss {}
impl super::Gfxss {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "Graphics Processing Unit."]
    #[inline(always)]
    pub const fn gfxss_gpu(self) -> crate::gfxss::GfxssGpu {
        unsafe { crate::gfxss::_GfxssGpu::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "Display Controller."]
    #[inline(always)]
    pub const fn gfxss_dc(self) -> crate::gfxss::GfxssDc {
        unsafe { crate::gfxss::_GfxssDc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(4096usize)) }
    }

    #[doc = "MIPI-DSI Host Controller."]
    #[inline(always)]
    pub const fn gfxss_mipidsi(self) -> crate::gfxss::GfxssMipidsi {
        unsafe {
            crate::gfxss::_GfxssMipidsi::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(8192usize))
        }
    }
}

#[doc = "Graphics Processing Unit."]
#[non_exhaustive]
pub struct _GfxssGpu;

#[doc = "Graphics Processing Unit."]
pub type GfxssGpu = &'static _GfxssGpu;

unsafe impl ::core::marker::Sync for _GfxssGpu {}
impl _GfxssGpu {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Platform IP standard configuration for GPU."]
    #[inline(always)]
    pub const fn mxgpu(self) -> crate::gfxss::gfxss_gpu::GfxssGpuMxgpu {
        unsafe {
            crate::gfxss::gfxss_gpu::_GfxssGpuMxgpu::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Host Interface Registers"]
    #[inline(always)]
    pub const fn gcnano(self) -> crate::gfxss::gfxss_gpu::GfxssGpuGcnano {
        unsafe {
            crate::gfxss::gfxss_gpu::_GfxssGpuGcnano::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(2048usize),
            )
        }
    }
}

unsafe impl AsPtr for _GfxssGpu {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod gfxss_gpu {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "Platform IP standard configuration for GPU."]
    #[non_exhaustive]
    pub struct _GfxssGpuMxgpu;

    #[doc = "Platform IP standard configuration for GPU."]
    pub type GfxssGpuMxgpu = &'static _GfxssGpuMxgpu;

    unsafe impl ::core::marker::Sync for _GfxssGpuMxgpu {}
    impl _GfxssGpuMxgpu {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "IP control."]
        #[inline(always)]
        pub const fn ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_mxgpu::Ctl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_gpu_mxgpu::Ctl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "IP status."]
        #[inline(always)]
        pub const fn status(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_mxgpu::Status_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<gfxss_gpu_mxgpu::Status_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "Interrupt status bits."]
        #[inline(always)]
        pub const fn intr(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_mxgpu::Intr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_gpu_mxgpu::Intr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "Interrupt set bits."]
        #[inline(always)]
        pub const fn intr_set(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_mxgpu::IntrSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_gpu_mxgpu::IntrSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "Interrupt mask bits."]
        #[inline(always)]
        pub const fn intr_mask(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_mxgpu::IntrMask_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_mxgpu::IntrMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(24usize),
                )
            }
        }

        #[doc = "Interrupt masked bits."]
        #[inline(always)]
        pub const fn intr_masked(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_mxgpu::IntrMasked_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_mxgpu::IntrMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(28usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _GfxssGpuMxgpu {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod gfxss_gpu_mxgpu {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ctl_SPEC;
        impl crate::sealed::RegSpec for Ctl_SPEC {
            type DataType = u32;
        }

        #[doc = "IP control."]
        pub type Ctl = crate::RegValueT<Ctl_SPEC>;

        impl Ctl {
            #[doc = "IP enable bit. When disabled (value 0), the functional state of the GCNano core is reset and its clock input gated. Access to MMIO of the core results in an AHB error response. Note, that the effect of this bit is delayed (see STATUS.CORE_RST). The core must be idle (no outstanding or pending AXI transactions) before clearing this bit."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct Status_SPEC;
        impl crate::sealed::RegSpec for Status_SPEC {
            type DataType = u32;
        }

        #[doc = "IP status."]
        pub type Status = crate::RegValueT<Status_SPEC>;

        impl Status {
            #[doc = "Reset state of the GCNano core (1 = in reset). This state is delayed to GFXSS_GPU reset. After reset de-activation it has to be checked for value 0 before the core can be used. After activation it has to be checked for value 1 before turning off the external clk_hf source."]
            #[inline(always)]
            pub fn core_rst(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Status {
            #[inline(always)]
            fn default() -> Status {
                <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Intr_SPEC;
        impl crate::sealed::RegSpec for Intr_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt status bits."]
        pub type Intr = crate::RegValueT<Intr_SPEC>;

        impl Intr {
            #[doc = "GCNanoLiteV core has signalled an interrupt. Writing a \'1\' to this field will reset the bit. Interrupt stats inside the core is not affected by this."]
            #[inline(always)]
            pub fn core(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrSet_SPEC;
        impl crate::sealed::RegSpec for IntrSet_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt set bits."]
        pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

        impl IntrSet {
            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn core_set(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrMask_SPEC;
        impl crate::sealed::RegSpec for IntrMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt mask bits."]
        pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

        impl IntrMask {
            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn core_mask(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrMasked_SPEC;
        impl crate::sealed::RegSpec for IntrMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt masked bits."]
        pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

        impl IntrMasked {
            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn core_masked(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrMasked {
            #[inline(always)]
            fn default() -> IntrMasked {
                <crate::RegValueT<IntrMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "Host Interface Registers"]
    #[non_exhaustive]
    pub struct _GfxssGpuGcnano;

    #[doc = "Host Interface Registers"]
    pub type GfxssGpuGcnano = &'static _GfxssGpuGcnano;

    unsafe impl ::core::marker::Sync for _GfxssGpuGcnano {}
    impl _GfxssGpuGcnano {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Clock Control Register."]
        #[inline(always)]
        pub const fn aqhiclockcontrol(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqhiclockcontrol_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqhiclockcontrol_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(0usize))
            }
        }

        #[doc = "Idle Status Register."]
        #[inline(always)]
        pub const fn aqhiidle(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqhiidle_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqhiidle_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "AXI Configuration Register."]
        #[inline(always)]
        pub const fn aqaxiconfig(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqaxiconfig_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqaxiconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(8usize))
            }
        }

        #[doc = "AXI Status Register. READ ONLY. Back-to-back read is forbidden to this register and can cause system hang. Please insert delay (nop operation) between two consecutive reads while accessing this register outside of VSI drivers."]
        #[inline(always)]
        pub const fn aqaxistatus(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqaxistatus_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqaxistatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "Interrupt Acknowledge Register.  Each bit represents a  corresponding event being triggered.  Reading from this  register clears the outstanding interrupt.  READ ONLY. When the access comes from a debugger (HMASTER\\[0\\] == 1), the clear by read function is disabled. Back-to-back read is forbidden to this register and can cause system hang. Please insert delay (nop operation) between two consecutive reads while accessing this register outside of VSI drivers."]
        #[inline(always)]
        pub const fn aqintracknowledge(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqintracknowledge_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqintracknowledge_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(16usize))
            }
        }

        #[doc = "Interrupt Enable Register.  Each bit enables a corresponding  event."]
        #[inline(always)]
        pub const fn aqintrenbl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqintrenbl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqintrenbl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "Chip Revsion Register.  Shows the revision for the chip in BCD.  This register has no set reset value.  It varies with the implementation. READ ONLY."]
        #[inline(always)]
        pub const fn gcchiprev(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Gcchiprev_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcchiprev_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Chip Date Register.  Shows the release date for the IP in YYYYMMDD (year/month/day) format.   This register has no set reset value.  It varies with the implementation. READ ONLY."]
        #[inline(always)]
        pub const fn gcchipdate(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Gcchipdate_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcchipdate_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Chip Patch Revision Register.  Patch revision level for the chip. It varies per release. READ ONLY"]
        #[inline(always)]
        pub const fn gcreghichippatchrev(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Gcreghichippatchrev_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcreghichippatchrev_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(152usize))
            }
        }

        #[doc = "Product Identification Register.  Shows Product ID. READ ONLY."]
        #[inline(always)]
        pub const fn gcproductid(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Gcproductid_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcproductid_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(168usize),
                )
            }
        }

        #[doc = "Module Power Control Register.  Control register for module level power controls."]
        #[inline(always)]
        pub const fn gcmodulepowercontrols(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_gpu_gcnano::Gcmodulepowercontrols_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcmodulepowercontrols_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(256usize))
            }
        }

        #[doc = "Module Power Module Control Register.  Module level control register."]
        #[inline(always)]
        pub const fn gcmodulepowermodulecontrol(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_gpu_gcnano::Gcmodulepowermodulecontrol_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_gpu_gcnano::Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(260usize))
            }
        }

        #[doc = "Module Power Module Status Register.  Module level control status."]
        #[inline(always)]
        pub const fn gcmodulepowermodulestatus(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_gpu_gcnano::Gcmodulepowermodulestatus_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_gpu_gcnano::Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(264usize))
            }
        }

        #[doc = "Memory Debug Register."]
        #[inline(always)]
        pub const fn aqmemorydebug(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Aqmemorydebug_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Aqmemorydebug_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(1044usize))
            }
        }

        #[doc = "Timing Control Register."]
        #[inline(always)]
        pub const fn aqregistertimingcontrol(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_gpu_gcnano::Aqregistertimingcontrol_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_gpu_gcnano::Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(1068usize))
            }
        }

        #[doc = "Fetch Command Buffer Base Address Register.  Address of the command buffer. The address must be 64-byte aligned."]
        #[inline(always)]
        pub const fn gcregfetchaddress(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Gcregfetchaddress_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcregfetchaddress_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(1280usize))
            }
        }

        #[doc = "Fetch Control Register.  Writing a non-zero value to this register starts the fetch  engine.  The FE will start fetching 64-bit commands and data  starting at the address specified by the gcregFetchAddress  register.  Make sure this count is large enough to fetch the  END command, otherwise the FE will wait until more data is  coming."]
        #[inline(always)]
        pub const fn gcregfetchcontrol(
            &self,
        ) -> &'static crate::common::Reg<gfxss_gpu_gcnano::Gcregfetchcontrol_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_gpu_gcnano::Gcregfetchcontrol_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(1284usize))
            }
        }

        #[doc = "Current Fetch Command Address Register.  Debugging register that defines the current address the FE is  fetching data from. READ ONLY."]
        #[inline(always)]
        pub const fn gcregcurrentfetchaddress(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_gpu_gcnano::Gcregcurrentfetchaddress_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_gpu_gcnano::Gcregcurrentfetchaddress_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(1288usize))
            }
        }
    }

    unsafe impl AsPtr for _GfxssGpuGcnano {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod gfxss_gpu_gcnano {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqhiclockcontrol_SPEC;
        impl crate::sealed::RegSpec for Aqhiclockcontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Control Register."]
        pub type Aqhiclockcontrol = crate::RegValueT<Aqhiclockcontrol_SPEC>;

        impl Aqhiclockcontrol {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_rsvd_1(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Disable 2D/VG clock when set to 1.  CLK2D_DIS should be controlled by software.  The AXI interface clock is the only block not stalled at that point.\n0: VG clock on\n1:VG clock off"]
            #[inline(always)]
            pub fn aqhiclockcontrol_clk2d_dis(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Core clock frequency scale value."]
            #[inline(always)]
            pub fn aqhiclockcontrol_fscale_val(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x7f,
                1,
                0,
                u8,
                u8,
                Aqhiclockcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    Aqhiclockcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Core clock frequency scale value enable.  When writing a 1 to this bit, it updates the frequency scale factor  with the value FSCALE_VAL\\[6:0\\].  The bit must be set back to 0 after that.  If this bit is set and FSCALE_VAL=0 (an invalid combination),  the HREADYOUT output signal will get stuck to 0."]
            #[inline(always)]
            pub fn aqhiclockcontrol_fscale_cmd_load(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "RAM clock gating: 0=automatic turn off RAM clock when RAM not accessed; 1=ram clock always on"]
            #[inline(always)]
            pub fn aqhiclockcontrol_disable_ram_clock_gating(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "0=Enable debug registers\n1=Disable debug registers"]
            #[inline(always)]
            pub fn aqhiclockcontrol_disable_debug_registers(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Soft resets the IP. Write 1 to reset, defaults to 0 after reset."]
            #[inline(always)]
            pub fn aqhiclockcontrol_soft_reset(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_disable_ram_power_optimization(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_rsvd_2(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_rsvd_3(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Aqhiclockcontrol_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,Aqhiclockcontrol_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "3D pipe is idle or not present: 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiclockcontrol_idle3_d(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Aqhiclockcontrol_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,Aqhiclockcontrol_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "2D pipe is idle or not present: 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiclockcontrol_idle2_d(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Aqhiclockcontrol_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<17,1,0,Aqhiclockcontrol_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "VG pipe is idle: 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiclockcontrol_idle_vg(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Aqhiclockcontrol_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<18,1,0,Aqhiclockcontrol_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_isolate_gpu(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, Aqhiclockcontrol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,Aqhiclockcontrol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_rsvd_4(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x1ff,
                1,
                0,
                u16,
                u16,
                Aqhiclockcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x1ff,
                    1,
                    0,
                    u16,
                    u16,
                    Aqhiclockcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiclockcontrol_rsvd_5(
                self,
            ) -> crate::common::RegisterField<
                29,
                0x7,
                1,
                0,
                u8,
                u8,
                Aqhiclockcontrol_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    29,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    Aqhiclockcontrol_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqhiclockcontrol {
            #[inline(always)]
            fn default() -> Aqhiclockcontrol {
                <crate::RegValueT<Aqhiclockcontrol_SPEC> as RegisterValue<_>>::new(461056)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqhiidle_SPEC;
        impl crate::sealed::RegSpec for Aqhiidle_SPEC {
            type DataType = u32;
        }

        #[doc = "Idle Status Register."]
        pub type Aqhiidle = crate::RegValueT<Aqhiidle_SPEC>;

        impl Aqhiidle {
            #[doc = "FE (Fetch Engine): 0=FE is busy; 1=FE is idle."]
            #[inline(always)]
            pub fn aqhiidle_idle_fe(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_de(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "PE (Pixel Engine): 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiidle_idle_pe(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_sh(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_pa(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_se(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_ra(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_tx(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "VG (Vector Graphics Engine): 1= VG is idle: 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiidle_idle_vg(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "IM (Image Engine): 1= IM is idle: 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiidle_idle_im(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_fp(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "TS (Tessellation Engine): 0=Busy: 1=Idle or not present"]
            #[inline(always)]
            pub fn aqhiidle_idle_ts(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_idle_blt(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqhiidle_unused(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x3ffff,
                1,
                0,
                u32,
                u32,
                Aqhiidle_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x3ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Aqhiidle_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "AXI low power mode: 0=not in low power mode; 1=in low power mode.\nUsing the AXI low power interface to make the GPU enter a low power mode will set this bit to 1."]
            #[inline(always)]
            pub fn aqhiidle_axi_lp(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Aqhiidle_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,Aqhiidle_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Aqhiidle {
            #[inline(always)]
            fn default() -> Aqhiidle {
                <crate::RegValueT<Aqhiidle_SPEC> as RegisterValue<_>>::new(2147483647)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqaxiconfig_SPEC;
        impl crate::sealed::RegSpec for Aqaxiconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "AXI Configuration Register."]
        pub type Aqaxiconfig = crate::RegValueT<Aqaxiconfig_SPEC>;

        impl Aqaxiconfig {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqaxiconfig_rsvd_1(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Set AWCACHE\\[3:0\\] value."]
            #[inline(always)]
            pub fn aqaxiconfig_awcache(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Set ARCACHE\\[3:0\\] value."]
            #[inline(always)]
            pub fn aqaxiconfig_arcache(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Configure AxDOMAIN value for shareable request. Not used for VG cores"]
            #[inline(always)]
            pub fn aqaxiconfig_axdomain_shared(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Configure AxDOMAIN value for non-shareable request. Not used for VG cores"]
            #[inline(always)]
            pub fn aqaxiconfig_axdomain_non_shared(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Configure AxCACHE value for shareable request. Not used for VG cores"]
            #[inline(always)]
            pub fn aqaxiconfig_axcache_override_shared(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqaxiconfig_rsvd_2(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqaxiconfig_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxiconfig_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqaxiconfig {
            #[inline(always)]
            fn default() -> Aqaxiconfig {
                <crate::RegValueT<Aqaxiconfig_SPEC> as RegisterValue<_>>::new(2236928)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqaxistatus_SPEC;
        impl crate::sealed::RegSpec for Aqaxistatus_SPEC {
            type DataType = u32;
        }

        #[doc = "AXI Status Register. READ ONLY. Back-to-back read is forbidden to this register and can cause system hang. Please insert delay (nop operation) between two consecutive reads while accessing this register outside of VSI drivers."]
        pub type Aqaxistatus = crate::RegValueT<Aqaxistatus_SPEC>;

        impl Aqaxistatus {
            #[doc = "The ID which caused illegal write access error."]
            #[inline(always)]
            pub fn aqaxistatus_wr_err_id(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Aqaxistatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxistatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "The ID which caused illegal read access error."]
            #[inline(always)]
            pub fn aqaxistatus_rd_err_id(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                Aqaxistatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Aqaxistatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "1=A write error is detected."]
            #[inline(always)]
            pub fn aqaxistatus_det_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Aqaxistatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,Aqaxistatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "1=A read error is detected."]
            #[inline(always)]
            pub fn aqaxistatus_det_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Aqaxistatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,Aqaxistatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqaxistatus_rsvd(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                Aqaxistatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    Aqaxistatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqaxistatus {
            #[inline(always)]
            fn default() -> Aqaxistatus {
                <crate::RegValueT<Aqaxistatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqintracknowledge_SPEC;
        impl crate::sealed::RegSpec for Aqintracknowledge_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt Acknowledge Register.  Each bit represents a  corresponding event being triggered.  Reading from this  register clears the outstanding interrupt.  READ ONLY. When the access comes from a debugger (HMASTER\\[0\\] == 1), the clear by read function is disabled. Back-to-back read is forbidden to this register and can cause system hang. Please insert delay (nop operation) between two consecutive reads while accessing this register outside of VSI drivers."]
        pub type Aqintracknowledge = crate::RegValueT<Aqintracknowledge_SPEC>;

        impl Aqintracknowledge {
            #[doc = "For each interrupt event, 0=Clear, 1=Interrupt Active.  For all cores: Bit 31 is AXI_BUS_ERROR. 0=No error, 1=Interrupt Active."]
            #[inline(always)]
            pub fn aqintracknowledge_intr_vec(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Aqintracknowledge_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Aqintracknowledge_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqintracknowledge {
            #[inline(always)]
            fn default() -> Aqintracknowledge {
                <crate::RegValueT<Aqintracknowledge_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqintrenbl_SPEC;
        impl crate::sealed::RegSpec for Aqintrenbl_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt Enable Register.  Each bit enables a corresponding  event."]
        pub type Aqintrenbl = crate::RegValueT<Aqintrenbl_SPEC>;

        impl Aqintrenbl {
            #[doc = "0=Disable Interrupt; 1=Enable interrupt."]
            #[inline(always)]
            pub fn aqintrenbl_intr_enbl_vec(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Aqintrenbl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Aqintrenbl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqintrenbl {
            #[inline(always)]
            fn default() -> Aqintrenbl {
                <crate::RegValueT<Aqintrenbl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcchiprev_SPEC;
        impl crate::sealed::RegSpec for Gcchiprev_SPEC {
            type DataType = u32;
        }

        #[doc = "Chip Revsion Register.  Shows the revision for the chip in BCD.  This register has no set reset value.  It varies with the implementation. READ ONLY."]
        pub type Gcchiprev = crate::RegValueT<Gcchiprev_SPEC>;

        impl Gcchiprev {
            #[doc = "Revision. This value may vary between releases and can be ignored during test."]
            #[inline(always)]
            pub fn gcchiprev_rev(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcchiprev_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcchiprev_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcchiprev {
            #[inline(always)]
            fn default() -> Gcchiprev {
                <crate::RegValueT<Gcchiprev_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcchipdate_SPEC;
        impl crate::sealed::RegSpec for Gcchipdate_SPEC {
            type DataType = u32;
        }

        #[doc = "Chip Date Register.  Shows the release date for the IP in YYYYMMDD (year/month/day) format.   This register has no set reset value.  It varies with the implementation. READ ONLY."]
        pub type Gcchipdate = crate::RegValueT<Gcchipdate_SPEC>;

        impl Gcchipdate {
            #[doc = "Date. This value will vary each release and can be ignored during test."]
            #[inline(always)]
            pub fn gcchipdate_date(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcchipdate_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcchipdate_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcchipdate {
            #[inline(always)]
            fn default() -> Gcchipdate {
                <crate::RegValueT<Gcchipdate_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcreghichippatchrev_SPEC;
        impl crate::sealed::RegSpec for Gcreghichippatchrev_SPEC {
            type DataType = u32;
        }

        #[doc = "Chip Patch Revision Register.  Patch revision level for the chip. It varies per release. READ ONLY"]
        pub type Gcreghichippatchrev = crate::RegValueT<Gcreghichippatchrev_SPEC>;

        impl Gcreghichippatchrev {
            #[doc = "Patch Revision. This value will vary each release and can be ignored during test."]
            #[inline(always)]
            pub fn gcreghichippatchrev_patch_rev(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcreghichippatchrev_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcreghichippatchrev_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcreghichippatchrev_rsvd(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xffffff,
                1,
                0,
                u32,
                u32,
                Gcreghichippatchrev_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcreghichippatchrev_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcreghichippatchrev {
            #[inline(always)]
            fn default() -> Gcreghichippatchrev {
                <crate::RegValueT<Gcreghichippatchrev_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcproductid_SPEC;
        impl crate::sealed::RegSpec for Gcproductid_SPEC {
            type DataType = u32;
        }

        #[doc = "Product Identification Register.  Shows Product ID. READ ONLY."]
        pub type Gcproductid = crate::RegValueT<Gcproductid_SPEC>;

        impl Gcproductid {
            #[doc = "0:None-no extra letter on the product name for this core; 1:Nano; 5:NanoUltra."]
            #[inline(always)]
            pub fn gcproductid_grade_level(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcproductid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcproductid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Product number is 265."]
            #[inline(always)]
            pub fn gcproductid_num(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xfffff,
                1,
                0,
                u32,
                u32,
                Gcproductid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xfffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcproductid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Product Type is 3: VG (Vector Graphics)."]
            #[inline(always)]
            pub fn gcproductid_type(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcproductid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcproductid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcproductid_rsvd(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcproductid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcproductid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcproductid {
            #[inline(always)]
            fn default() -> Gcproductid {
                <crate::RegValueT<Gcproductid_SPEC> as RegisterValue<_>>::new(50341461)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcmodulepowercontrols_SPEC;
        impl crate::sealed::RegSpec for Gcmodulepowercontrols_SPEC {
            type DataType = u32;
        }

        #[doc = "Module Power Control Register.  Control register for module level power controls."]
        pub type Gcmodulepowercontrols = crate::RegValueT<Gcmodulepowercontrols_SPEC>;

        impl Gcmodulepowercontrols {
            #[doc = "0=module clock always on\n1=If the corresponding bit in GCMODULEPOWERMODULECONTROL is configured as 0, the clock will be turned off when the module is not working."]
            #[inline(always)]
            pub fn gcmodulepowercontrols_enable_module_clock_gating(
                self,
            ) -> crate::common::RegisterFieldBool<
                0,
                1,
                0,
                Gcmodulepowercontrols_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    0,
                    1,
                    0,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Disables module level clock gating for stall condition: 0=module clock can be turned off for stall condition\n1=module clock can not be turned off for stall condition"]
            #[inline(always)]
            pub fn gcmodulepowercontrols_disable_stall_module_clock_gating(
                self,
            ) -> crate::common::RegisterFieldBool<
                1,
                1,
                0,
                Gcmodulepowercontrols_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    1,
                    1,
                    0,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Disables module level clock gating for starve/idle condition:0=module clock can be turned off for starve/idle condition\n1=module clock can not be turned off for starve/idle condition"]
            #[inline(always)]
            pub fn gcmodulepowercontrols_disable_starve_module_clock_gating(
                self,
            ) -> crate::common::RegisterFieldBool<
                2,
                1,
                0,
                Gcmodulepowercontrols_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    2,
                    1,
                    0,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowercontrols_rsvd_1(
                self,
            ) -> crate::common::RegisterFieldBool<
                3,
                1,
                0,
                Gcmodulepowercontrols_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    3,
                    1,
                    0,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Number of clock cycles to wait after turning on the clock: 0-15 cycles"]
            #[inline(always)]
            pub fn gcmodulepowercontrols_turn_on_counter(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcmodulepowercontrols_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowercontrols_rsvd_2(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcmodulepowercontrols_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Counter value for clock gating the module if the module is idle for  this amount of clock cycles."]
            #[inline(always)]
            pub fn gcmodulepowercontrols_turn_off_counter(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Gcmodulepowercontrols_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcmodulepowercontrols_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcmodulepowercontrols {
            #[inline(always)]
            fn default() -> Gcmodulepowercontrols {
                <crate::RegValueT<Gcmodulepowercontrols_SPEC> as RegisterValue<_>>::new(1310752)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcmodulepowermodulecontrol_SPEC;
        impl crate::sealed::RegSpec for Gcmodulepowermodulecontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Module Power Module Control Register.  Module level control register."]
        pub type Gcmodulepowermodulecontrol = crate::RegValueT<Gcmodulepowermodulecontrol_SPEC>;

        impl Gcmodulepowermodulecontrol {
            #[doc = "Disables module level clock gating for FE( Fetch Engine): 0=the module clock can be turned off when the module not working\n1=the module clock always on"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_disable_module_clock_gating_fe(
                self,
            ) -> crate::common::RegisterFieldBool<
                0,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    0,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_rsvd_1(
                self,
            ) -> crate::common::RegisterFieldBool<
                1,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    1,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Disables module level clock gating for PE(Pixel Engine) : 0=the module clock can be turned off when the module not working\n1=the module clock always on"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_disable_module_clock_gating_pe(
                self,
            ) -> crate::common::RegisterFieldBool<
                2,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    2,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_rsvd_2(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1f,
                1,
                0,
                u8,
                u8,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Disables module level clock gating for VG(Vector Graphics Engine): 0=the module clock can be turned off when the module not working\n1=the module clock always on"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_disable_module_clock_gating_vg(
                self,
            ) -> crate::common::RegisterFieldBool<
                8,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    8,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Disables module level clock gating for IM(Image Engine): 0=the module clock can be turned off when the module not working\n1=the module clock always on"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_disable_module_clock_gating_im(
                self,
            ) -> crate::common::RegisterFieldBool<
                9,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    9,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_rsvd_3(
                self,
            ) -> crate::common::RegisterFieldBool<
                10,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    10,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Disables module level clock gating for TS(Tessellation Engine): 0=the module clock can be turned off when the module not working\n1=the module clock always on"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_disable_module_clock_gating_ts(
                self,
            ) -> crate::common::RegisterFieldBool<
                11,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    11,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_disable_module_clock_gating_flexa(
                self,
            ) -> crate::common::RegisterFieldBool<
                12,
                1,
                0,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    12,
                    1,
                    0,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulecontrol_rsvd_4(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                Gcmodulepowermodulecontrol_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcmodulepowermodulecontrol_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcmodulepowermodulecontrol {
            #[inline(always)]
            fn default() -> Gcmodulepowermodulecontrol {
                <crate::RegValueT<Gcmodulepowermodulecontrol_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcmodulepowermodulestatus_SPEC;
        impl crate::sealed::RegSpec for Gcmodulepowermodulestatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Module Power Module Status Register.  Module level control status."]
        pub type Gcmodulepowermodulestatus = crate::RegValueT<Gcmodulepowermodulestatus_SPEC>;

        impl Gcmodulepowermodulestatus {
            #[doc = "Module level clock gating is ON for FE: 0=FE module clock is turned on.\n1=FE module clock is turned off."]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_module_clock_gated_fe(
                self,
            ) -> crate::common::RegisterFieldBool<
                0,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    0,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_rsvd_1(
                self,
            ) -> crate::common::RegisterFieldBool<
                1,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    1,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Module level clock gating is ON for PE: 0=PE module clock is turned on.\n1=PE module clock is turned off."]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_module_clock_gated_pe(
                self,
            ) -> crate::common::RegisterFieldBool<
                2,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    2,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_rsvd_2(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1f,
                1,
                0,
                u8,
                u8,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Module level clock gating is ON for VG: 0=VG module clock is turned on.\n1=VG module clock is turned off."]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_module_clock_gated_vg(
                self,
            ) -> crate::common::RegisterFieldBool<
                8,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    8,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Module level clock gating is ON for IM: 0=IM module clock is turned on.\n1=IM module clock is turned off."]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_module_clock_gated_im(
                self,
            ) -> crate::common::RegisterFieldBool<
                9,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    9,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Module level clock gating is ON for TS: 0=TS module clock is turned on.\n1=TS module clock is turned off."]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_module_clock_gated_ts(
                self,
            ) -> crate::common::RegisterFieldBool<
                11,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    11,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_module_clock_gated_flexa(
                self,
            ) -> crate::common::RegisterFieldBool<
                12,
                1,
                0,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    12,
                    1,
                    0,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcmodulepowermodulestatus_rsvd_3(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                Gcmodulepowermodulestatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcmodulepowermodulestatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcmodulepowermodulestatus {
            #[inline(always)]
            fn default() -> Gcmodulepowermodulestatus {
                <crate::RegValueT<Gcmodulepowermodulestatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqmemorydebug_SPEC;
        impl crate::sealed::RegSpec for Aqmemorydebug_SPEC {
            type DataType = u32;
        }

        #[doc = "Memory Debug Register."]
        pub type Aqmemorydebug = crate::RegValueT<Aqmemorydebug_SPEC>;

        impl Aqmemorydebug {
            #[doc = "Limits the total number of outstanding read requests."]
            #[inline(always)]
            pub fn aqmemorydebug_max_outstanding_reads(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqmemorydebug_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqmemorydebug_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqmemorydebug_rsvd_1(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqmemorydebug_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqmemorydebug_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqmemorydebug_rsvd_2(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Aqmemorydebug_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Aqmemorydebug_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqmemorydebug_rsvd_3(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x3,
                1,
                0,
                u8,
                u8,
                Aqmemorydebug_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    17,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Aqmemorydebug_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqmemorydebug_rsvd_4(
                self,
            ) -> crate::common::RegisterField<
                19,
                0x1f,
                1,
                0,
                u8,
                u8,
                Aqmemorydebug_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    19,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Aqmemorydebug_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqmemorydebug_rsvd_5(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqmemorydebug_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqmemorydebug_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqmemorydebug {
            #[inline(always)]
            fn default() -> Aqmemorydebug {
                <crate::RegValueT<Aqmemorydebug_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Aqregistertimingcontrol_SPEC;
        impl crate::sealed::RegSpec for Aqregistertimingcontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Timing Control Register."]
        pub type Aqregistertimingcontrol = crate::RegValueT<Aqregistertimingcontrol_SPEC>;

        impl Aqregistertimingcontrol {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqregistertimingcontrol_for_rf1p(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqregistertimingcontrol_for_rf2p(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Aqregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqregistertimingcontrol_fast_rtc(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                Aqregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqregistertimingcontrol_fast_wtc(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                Aqregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqregistertimingcontrol_power_down(
                self,
            ) -> crate::common::RegisterFieldBool<
                20,
                1,
                0,
                Aqregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    20,
                    1,
                    0,
                    Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aqregistertimingcontrol_rsvd(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                Aqregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    Aqregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Aqregistertimingcontrol {
            #[inline(always)]
            fn default() -> Aqregistertimingcontrol {
                <crate::RegValueT<Aqregistertimingcontrol_SPEC> as RegisterValue<_>>::new(196608)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregfetchaddress_SPEC;
        impl crate::sealed::RegSpec for Gcregfetchaddress_SPEC {
            type DataType = u32;
        }

        #[doc = "Fetch Command Buffer Base Address Register.  Address of the command buffer. The address must be 64-byte aligned."]
        pub type Gcregfetchaddress = crate::RegValueT<Gcregfetchaddress_SPEC>;

        impl Gcregfetchaddress {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcregfetchaddress_type(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                gcregfetchaddress::GcregfetchaddressType,
                gcregfetchaddress::GcregfetchaddressType,
                Gcregfetchaddress_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    gcregfetchaddress::GcregfetchaddressType,
                    gcregfetchaddress::GcregfetchaddressType,
                    Gcregfetchaddress_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "fetch address"]
            #[inline(always)]
            pub fn gcregfetchaddress_address(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                Gcregfetchaddress_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregfetchaddress_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregfetchaddress {
            #[inline(always)]
            fn default() -> Gcregfetchaddress {
                <crate::RegValueT<Gcregfetchaddress_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregfetchaddress {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregfetchaddressType_SPEC;
            pub type GcregfetchaddressType =
                crate::EnumBitfieldStruct<u8, GcregfetchaddressType_SPEC>;
            impl GcregfetchaddressType {
                #[doc = "(none)"]
                pub const SYSTEM: Self = Self::new(0);

                #[doc = "(none)"]
                pub const VIRTUAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const LOCAL: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregfetchcontrol_SPEC;
        impl crate::sealed::RegSpec for Gcregfetchcontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Fetch Control Register.  Writing a non-zero value to this register starts the fetch  engine.  The FE will start fetching 64-bit commands and data  starting at the address specified by the gcregFetchAddress  register.  Make sure this count is large enough to fetch the  END command, otherwise the FE will wait until more data is  coming."]
        pub type Gcregfetchcontrol = crate::RegValueT<Gcregfetchcontrol_SPEC>;

        impl Gcregfetchcontrol {
            #[doc = "Number of 64-bit words to fetch.  21 bits is enough for 16 MB."]
            #[inline(always)]
            pub fn gcregfetchcontrol_count(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fffff,
                1,
                0,
                u32,
                u32,
                Gcregfetchcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregfetchcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gcregfetchcontrol_rsvd(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                Gcregfetchcontrol_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregfetchcontrol_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregfetchcontrol {
            #[inline(always)]
            fn default() -> Gcregfetchcontrol {
                <crate::RegValueT<Gcregfetchcontrol_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregcurrentfetchaddress_SPEC;
        impl crate::sealed::RegSpec for Gcregcurrentfetchaddress_SPEC {
            type DataType = u32;
        }

        #[doc = "Current Fetch Command Address Register.  Debugging register that defines the current address the FE is  fetching data from. READ ONLY."]
        pub type Gcregcurrentfetchaddress = crate::RegValueT<Gcregcurrentfetchaddress_SPEC>;

        impl Gcregcurrentfetchaddress {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregcurrentfetchaddress_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregcurrentfetchaddress_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregcurrentfetchaddress_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregcurrentfetchaddress {
            #[inline(always)]
            fn default() -> Gcregcurrentfetchaddress {
                <crate::RegValueT<Gcregcurrentfetchaddress_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "Display Controller."]
#[non_exhaustive]
pub struct _GfxssDc;

#[doc = "Display Controller."]
pub type GfxssDc = &'static _GfxssDc;

unsafe impl ::core::marker::Sync for _GfxssDc {}
impl _GfxssDc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Platform IP standard configuration for DC."]
    #[inline(always)]
    pub const fn mxdc(self) -> crate::gfxss::gfxss_dc::GfxssDcMxdc {
        unsafe {
            crate::gfxss::gfxss_dc::_GfxssDcMxdc::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Host Interface Registers"]
    #[inline(always)]
    pub const fn dcnano(self) -> crate::gfxss::gfxss_dc::GfxssDcDcnano {
        unsafe {
            crate::gfxss::gfxss_dc::_GfxssDcDcnano::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(2048usize),
            )
        }
    }
}

unsafe impl AsPtr for _GfxssDc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod gfxss_dc {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "Platform IP standard configuration for DC."]
    #[non_exhaustive]
    pub struct _GfxssDcMxdc;

    #[doc = "Platform IP standard configuration for DC."]
    pub type GfxssDcMxdc = &'static _GfxssDcMxdc;

    unsafe impl ::core::marker::Sync for _GfxssDcMxdc {}
    impl _GfxssDcMxdc {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "IP control."]
        #[inline(always)]
        pub const fn ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Ctl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Ctl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Clock control."]
        #[inline(always)]
        pub const fn clk_ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::ClkCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::ClkCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "IO enable control."]
        #[inline(always)]
        pub const fn io_ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::IoCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::IoCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "IP status."]
        #[inline(always)]
        pub const fn status(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Status_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Status_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "Interrupt status."]
        #[inline(always)]
        pub const fn intr(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Intr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Intr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "Interrupt set bits."]
        #[inline(always)]
        pub const fn intr_set(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::IntrSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::IntrSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "Interrupt mask bits."]
        #[inline(always)]
        pub const fn intr_mask(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::IntrMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::IntrMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(24usize),
                )
            }
        }

        #[doc = "Interrupt masked bits."]
        #[inline(always)]
        pub const fn intr_masked(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::IntrMasked_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::IntrMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(28usize),
                )
            }
        }

        #[doc = "Address 0 for interrupt generation."]
        #[inline(always)]
        pub const fn addr0_int(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Addr0Int_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Addr0Int_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "Address 1 for interrupt generation."]
        #[inline(always)]
        pub const fn addr1_int(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Addr1Int_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Addr1Int_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Address 2 for interrupt generation."]
        #[inline(always)]
        pub const fn addr2_int(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Addr2Int_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Addr2Int_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Address 3 for interrupt generation."]
        #[inline(always)]
        pub const fn addr3_int(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Addr3Int_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Addr3Int_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(44usize),
                )
            }
        }

        #[doc = "Control options for the RLAD decoder."]
        #[inline(always)]
        pub const fn rlad_ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::RladCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::RladCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
            }
        }

        #[doc = "Properties of the uncompressed image."]
        #[inline(always)]
        pub const fn rlad_img(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::RladImg_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::RladImg_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(68usize),
                )
            }
        }

        #[doc = "Configuration of the encoder that compressed the image."]
        #[inline(always)]
        pub const fn rlad_enc(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::RladEnc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::RladEnc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(72usize),
                )
            }
        }

        #[doc = "Properties of the compressed image data buffer."]
        #[inline(always)]
        pub const fn rlad_buf0(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::RladBuf0_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::RladBuf0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(76usize),
                )
            }
        }

        #[doc = "Properties of the compressed image data buffer."]
        #[inline(always)]
        pub const fn rlad_buf1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::RladBuf1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::RladBuf1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(80usize),
                )
            }
        }

        #[doc = "RLAD decoder status."]
        #[inline(always)]
        pub const fn rlad_status(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::RladStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::RladStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(84usize),
                )
            }
        }

        #[doc = "GFXSS IP and desig release identification (with DC, GPU and MIPIDSI)."]
        #[inline(always)]
        pub const fn ipidentifier(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_mxdc::Ipidentifier_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_mxdc::Ipidentifier_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(112usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _GfxssDcMxdc {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod gfxss_dc_mxdc {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ctl_SPEC;
        impl crate::sealed::RegSpec for Ctl_SPEC {
            type DataType = u32;
        }

        #[doc = "IP control."]
        pub type Ctl = crate::RegValueT<Ctl_SPEC>;

        impl Ctl {
            #[doc = "IP enable bit. When disabled (value 0), the functional state of the DCNano core is reset and its clock input gated. Access to MMIO of the core results in an AHB error response. Note, that the effect of this bit is delayed (see STATUS.CORE_RST). The core must be idle (no outstanding or pending AXI transactions) before clearing this bit."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct ClkCtl_SPEC;
        impl crate::sealed::RegSpec for ClkCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock control."]
        pub type ClkCtl = crate::RegValueT<ClkCtl_SPEC>;

        impl ClkCtl {
            #[doc = "Setup for DC core and AXI clock. Must only be set to 0 if clk_hf is not faster than 200 MHz. Change only while CTL.ENABLED is off."]
            #[inline(always)]
            pub fn clk_core(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                clk_ctl::ClkCore,
                clk_ctl::ClkCore,
                ClkCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    clk_ctl::ClkCore,
                    clk_ctl::ClkCore,
                    ClkCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Setup of the fractional divider to generate clk_hf_div. In DPI mode the output is the pixel clock. In DBI Type C mode it\'s two times the serial clock. Format of programmed value is unsigned fix-point 10.16. It must not be set to a value smaller than 2.0 (= 0x020000). It can be set to 0, which results in no clock being generated. Change only while CTL.ENABLED is off."]
            #[inline(always)]
            pub fn clk_div(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                ClkCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3ffffff,
                    1,
                    0,
                    u32,
                    u32,
                    ClkCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ClkCtl {
            #[inline(always)]
            fn default() -> ClkCtl {
                <crate::RegValueT<ClkCtl_SPEC> as RegisterValue<_>>::new(33554433)
            }
        }
        pub mod clk_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ClkCore_SPEC;
            pub type ClkCore = crate::EnumBitfieldStruct<u8, ClkCore_SPEC>;
            impl ClkCore {
                #[doc = "Core clock is clk_hf."]
                pub const HF_DIV_1: Self = Self::new(0);

                #[doc = "Core clock is clk_hf divided by 2."]
                pub const HF_DIV_2: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IoCtl_SPEC;
        impl crate::sealed::RegSpec for IoCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "IO enable control."]
        pub type IoCtl = crate::RegValueT<IoCtl_SPEC>;

        impl IoCtl {
            #[doc = "Enable control for IO cells in DBI Type C mode (1 = enabled). CTL.ENABLED must also be 1."]
            #[inline(always)]
            pub fn spi_enabled(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Controls if the enable for spi_dout is separately controlled by the DCNano core with dbiTypecSdoEn signal (0 = yes, 1 = no). Field has no effect if SPI_ENABLED is 0."]
            #[inline(always)]
            pub fn spi_sdoen(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable control for IO cells in DPI mode (1 = enabled). CTL.ENABLED must also be 1."]
            #[inline(always)]
            pub fn dpi_enabled(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable control for IO cells in DBI Type A/B mode (1 = enabled). CTL.ENABLED must also be 1."]
            #[inline(always)]
            pub fn dbi_enabled(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IoCtl {
            #[inline(always)]
            fn default() -> IoCtl {
                <crate::RegValueT<IoCtl_SPEC> as RegisterValue<_>>::new(65795)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Status_SPEC;
        impl crate::sealed::RegSpec for Status_SPEC {
            type DataType = u32;
        }

        #[doc = "IP status."]
        pub type Status = crate::RegValueT<Status_SPEC>;

        impl Status {
            #[doc = "Reset state of the DCNano core (1 = in reset). This state is delayed to GFXSS_DC reset. After reset de-activation it has to be checked for value 0 before the core can be used. After activation it has to be checked for value 1 before turning off the external clk_hf source."]
            #[inline(always)]
            pub fn core_rst(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Status {
            #[inline(always)]
            fn default() -> Status {
                <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Intr_SPEC;
        impl crate::sealed::RegSpec for Intr_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt status."]
        pub type Intr = crate::RegValueT<Intr_SPEC>;

        impl Intr {
            #[doc = "DCNano core has signalled an interrupt. Writing a \'1\' to this field will reset the bit. Interrupt status inside the core is not affected by this."]
            #[inline(always)]
            pub fn core(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Read access to INT_ADDR0 completed. Writing a \'1\' to this field will reset the bit."]
            #[inline(always)]
            pub fn addr0(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Read access to INT_ADDR1 completed. Writing a \'1\' to this field will reset the bit."]
            #[inline(always)]
            pub fn addr1(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Read access to INT_ADDR2 completed. Writing a \'1\' to this field will reset the bit."]
            #[inline(always)]
            pub fn addr2(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Read access to INT_ADDR3 completed. Writing a \'1\' to this field will reset the bit."]
            #[inline(always)]
            pub fn addr3(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "The RLAD decoder has entered fail state (see RLAD_STATUS register). Writing a \'1\' to this field will reset the bit."]
            #[inline(always)]
            pub fn rlad_error(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrSet_SPEC;
        impl crate::sealed::RegSpec for IntrSet_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt set bits."]
        pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

        impl IntrSet {
            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn core_set(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn addr0_set(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn addr1_set(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn addr2_set(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn addr3_set(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn rlad_error_set(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrMask_SPEC;
        impl crate::sealed::RegSpec for IntrMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt mask bits."]
        pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

        impl IntrMask {
            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn core_mask(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn addr0_mask(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn addr1_mask(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn addr2_mask(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn addr3_mask(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn rlad_error_mask(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrMasked_SPEC;
        impl crate::sealed::RegSpec for IntrMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt masked bits."]
        pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

        impl IntrMasked {
            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn core_masked(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn addr0_masked(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn addr1_masked(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn addr2_masked(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn addr3_masked(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn rlad_error_masked(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
        pub struct Addr0Int_SPEC;
        impl crate::sealed::RegSpec for Addr0Int_SPEC {
            type DataType = u32;
        }

        #[doc = "Address 0 for interrupt generation."]
        pub type Addr0Int = crate::RegValueT<Addr0Int_SPEC>;

        impl Addr0Int {
            #[doc = "A completed read access to this memory address will set INTR.ADDR0. The shadow values of all address fields are copied into the active configuration when a display frame has completed and GCREGPANELCONTROL_VALID was set before in DCNANO."]
            #[inline(always)]
            pub fn addr0_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Addr0Int_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Addr0Int_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Addr0Int {
            #[inline(always)]
            fn default() -> Addr0Int {
                <crate::RegValueT<Addr0Int_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Addr1Int_SPEC;
        impl crate::sealed::RegSpec for Addr1Int_SPEC {
            type DataType = u32;
        }

        #[doc = "Address 1 for interrupt generation."]
        pub type Addr1Int = crate::RegValueT<Addr1Int_SPEC>;

        impl Addr1Int {
            #[doc = "A completed read access to this memory address will set INTR.ADDR1."]
            #[inline(always)]
            pub fn addr1_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Addr1Int_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Addr1Int_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Addr1Int {
            #[inline(always)]
            fn default() -> Addr1Int {
                <crate::RegValueT<Addr1Int_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Addr2Int_SPEC;
        impl crate::sealed::RegSpec for Addr2Int_SPEC {
            type DataType = u32;
        }

        #[doc = "Address 2 for interrupt generation."]
        pub type Addr2Int = crate::RegValueT<Addr2Int_SPEC>;

        impl Addr2Int {
            #[doc = "A completed read access to this memory address will set INTR.ADDR2."]
            #[inline(always)]
            pub fn addr2_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Addr2Int_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Addr2Int_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Addr2Int {
            #[inline(always)]
            fn default() -> Addr2Int {
                <crate::RegValueT<Addr2Int_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Addr3Int_SPEC;
        impl crate::sealed::RegSpec for Addr3Int_SPEC {
            type DataType = u32;
        }

        #[doc = "Address 3 for interrupt generation."]
        pub type Addr3Int = crate::RegValueT<Addr3Int_SPEC>;

        impl Addr3Int {
            #[doc = "A completed read access to this memory address will set INTR.ADDR3."]
            #[inline(always)]
            pub fn addr3_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Addr3Int_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Addr3Int_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Addr3Int {
            #[inline(always)]
            fn default() -> Addr3Int {
                <crate::RegValueT<Addr3Int_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RladCtl_SPEC;
        impl crate::sealed::RegSpec for RladCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Control options for the RLAD decoder."]
        pub type RladCtl = crate::RegValueT<RladCtl_SPEC>;

        impl RladCtl {
            #[doc = "When set to 0, the RLAD decoder is disabled. It\'s clock tree is gated and the functional logic reset. All RLAD configuration fields, including this enable field, are shadowed. The shadow values are copied into the active configuration when a display frame has completed and GCREGPANELCONTROL_VALID was set before in DCNANO. Once the load of shadows has been initiated by setting the VALID flag, the RLAD configuration fields must not be changed again before the frame complete interrupt. Beside inconsistent setup for a display frame, this can lead to data corruption of the active configuration."]
            #[inline(always)]
            pub fn rlad_enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, RladCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,RladCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rlad_layer(
                self,
            ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, RladCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x3,1,0,u8,u8,RladCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RladCtl {
            #[inline(always)]
            fn default() -> RladCtl {
                <crate::RegValueT<RladCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RladImg_SPEC;
        impl crate::sealed::RegSpec for RladImg_SPEC {
            type DataType = u32;
        }

        #[doc = "Properties of the uncompressed image."]
        pub type RladImg = crate::RegValueT<RladImg_SPEC>;

        impl RladImg {
            #[doc = "Width of the image in number of pixels minus one. The DC layer must be setup for the same width."]
            #[inline(always)]
            pub fn rlad_width(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                RladImg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    RladImg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Height of the image in number of lines minus one. The DC layer must be setup for the same height."]
            #[inline(always)]
            pub fn rlad_height(
                self,
            ) -> crate::common::RegisterField<
                14,
                0xfff,
                1,
                0,
                u16,
                u16,
                RladImg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    14,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    RladImg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Color format of the uncompressed image. The RLAD block converts the configured format after decompression to ARGB8888, which is the format the DC layer has to be configured for (in linear order and with component swizzle ARGB). Alpha value is set to 255 for RGB and GRAY formats."]
            #[inline(always)]
            pub fn rlad_format(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                rlad_img::RladFormat,
                rlad_img::RladFormat,
                RladImg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    rlad_img::RladFormat,
                    rlad_img::RladFormat,
                    RladImg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RladImg {
            #[inline(always)]
            fn default() -> RladImg {
                <crate::RegValueT<RladImg_SPEC> as RegisterValue<_>>::new(1073741824)
            }
        }
        pub mod rlad_img {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct RladFormat_SPEC;
            pub type RladFormat = crate::EnumBitfieldStruct<u8, RladFormat_SPEC>;
            impl RladFormat {
                #[doc = "N/A"]
                pub const ARGB_4444: Self = Self::new(1);

                #[doc = "N/A"]
                pub const ARGB_1555: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RGB_565: Self = Self::new(3);

                #[doc = "N/A"]
                pub const ARGB_8888: Self = Self::new(4);

                #[doc = "N/A"]
                pub const RGB_888: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RGB_666: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RGB_444: Self = Self::new(7);

                #[doc = "N/A"]
                pub const GRAY_8: Self = Self::new(8);

                #[doc = "N/A"]
                pub const GRAY_6: Self = Self::new(9);

                #[doc = "N/A"]
                pub const GRAY_4: Self = Self::new(10);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RladEnc_SPEC;
        impl crate::sealed::RegSpec for RladEnc_SPEC {
            type DataType = u32;
        }

        #[doc = "Configuration of the encoder that compressed the image."]
        pub type RladEnc = crate::RegValueT<RladEnc_SPEC>;

        impl RladEnc {
            #[doc = "Encoding mode."]
            #[inline(always)]
            pub fn rlad_mode(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                rlad_enc::RladMode,
                rlad_enc::RladMode,
                RladEnc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    rlad_enc::RladMode,
                    rlad_enc::RladMode,
                    RladEnc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Max number of red channel bits (used for RLAD modes only)."]
            #[inline(always)]
            pub fn rlad_bits_r(
                self,
            ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, RladEnc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xf,1,0,u8,u8,RladEnc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Max number of green channel bits (used for RLAD modes only)."]
            #[inline(always)]
            pub fn rlad_bits_g(
                self,
            ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, RladEnc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<20,0xf,1,0,u8,u8,RladEnc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Max number of blue channel bits (used for RLAD modes only)."]
            #[inline(always)]
            pub fn rlad_bits_b(
                self,
            ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, RladEnc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0xf,1,0,u8,u8,RladEnc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Max number of alpha channel bits (used for RLAD modes only)."]
            #[inline(always)]
            pub fn rlad_bits_a(
                self,
            ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, RladEnc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<28,0xf,1,0,u8,u8,RladEnc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RladEnc {
            #[inline(always)]
            fn default() -> RladEnc {
                <crate::RegValueT<RladEnc_SPEC> as RegisterValue<_>>::new(2290614272)
            }
        }
        pub mod rlad_enc {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct RladMode_SPEC;
            pub type RladMode = crate::EnumBitfieldStruct<u8, RladMode_SPEC>;
            impl RladMode {
                #[doc = "Run-Length Adaptive Dithering (lossy)."]
                pub const RLAD: Self = Self::new(0);

                #[doc = "RLAD with uniform package size (less efficient, but can force a consistent read bandwidth if needed)."]
                pub const RLAD_UNIFORM: Self = Self::new(1);

                #[doc = "Run-Length Adaptive (lossless)."]
                pub const RLA: Self = Self::new(2);

                #[doc = "Standard Run-Length (lossless)."]
                pub const RL: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RladBuf0_SPEC;
        impl crate::sealed::RegSpec for RladBuf0_SPEC {
            type DataType = u32;
        }

        #[doc = "Properties of the compressed image data buffer."]
        pub type RladBuf0 = crate::RegValueT<RladBuf0_SPEC>;

        impl RladBuf0 {
            #[doc = "Base address of the encoded image buffer in multiple of 128 bytes. The DC layer must be configured to the same base address and with the smallest possible stride value (aligned to 128 bytes)."]
            #[inline(always)]
            pub fn rlad_address(
                self,
            ) -> crate::common::RegisterField<
                7,
                0x1ffffff,
                1,
                0,
                u32,
                u32,
                RladBuf0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    7,
                    0x1ffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RladBuf0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RladBuf0 {
            #[inline(always)]
            fn default() -> RladBuf0 {
                <crate::RegValueT<RladBuf0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RladBuf1_SPEC;
        impl crate::sealed::RegSpec for RladBuf1_SPEC {
            type DataType = u32;
        }

        #[doc = "Properties of the compressed image data buffer."]
        pub type RladBuf1 = crate::RegValueT<RladBuf1_SPEC>;

        impl RladBuf1 {
            #[doc = "Size of the the encoded image in number of 32-bit words minus one. The buffer must be readable to the subsequent 128 bytes boundary."]
            #[inline(always)]
            pub fn rlad_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                RladBuf1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RladBuf1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RladBuf1 {
            #[inline(always)]
            fn default() -> RladBuf1 {
                <crate::RegValueT<RladBuf1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RladStatus_SPEC;
        impl crate::sealed::RegSpec for RladStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "RLAD decoder status."]
        pub type RladStatus = crate::RegValueT<RladStatus_SPEC>;

        impl RladStatus {
            #[doc = "The fail state is activated in case an error condition has been detected. This will also trigger the RLAD_ERROR interrupt. In that state the RLAD decoding process is stopped and the DC will only read null data. No more read accesses to the memory buffer are generated. The fail state is quit by disabling the DC via CTL.ENABLED."]
            #[inline(always)]
            pub fn rlad_failed(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                rlad_status::RladFailed,
                rlad_status::RladFailed,
                RladStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    rlad_status::RladFailed,
                    rlad_status::RladFailed,
                    RladStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RladStatus {
            #[inline(always)]
            fn default() -> RladStatus {
                <crate::RegValueT<RladStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod rlad_status {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct RladFailed_SPEC;
            pub type RladFailed = crate::EnumBitfieldStruct<u8, RladFailed_SPEC>;
            impl RladFailed {
                #[doc = "No fail state (= normal operation)."]
                pub const OFF: Self = Self::new(0);

                #[doc = "An AXI error response was received when reading compressed image data."]
                pub const AXI_ERROR: Self = Self::new(1);

                #[doc = "The RLAD_SIZE setting is inconsistent with the compressed image data (image decompression not complete when end of buffer was reached)."]
                pub const BUF_TOO_SMALL: Self = Self::new(2);

                #[doc = "The RLAD_SIZE setting is inconsistent with the compressed image data (image decompression completed before end of buffer was reached)."]
                pub const BUF_TOO_LARGE: Self = Self::new(3);

                #[doc = "The DC was reading the first pixel of a frame when it was not expected. This means an inconsistent setup of RLAD and DC configuration."]
                pub const DC_INVALID_SIZE: Self = Self::new(4);

                #[doc = "The DC was reading data with an unexpected burst length. This means an invalid buffer format was configured."]
                pub const DC_INVALID_FORMAT: Self = Self::new(5);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ipidentifier_SPEC;
        impl crate::sealed::RegSpec for Ipidentifier_SPEC {
            type DataType = u32;
        }

        #[doc = "GFXSS IP and desig release identification (with DC, GPU and MIPIDSI)."]
        pub type Ipidentifier = crate::RegValueT<Ipidentifier_SPEC>;

        impl Ipidentifier {
            #[doc = "Name of SOC Platform."]
            #[inline(always)]
            pub fn ipplatform(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                ipidentifier::Ipplatform,
                ipidentifier::Ipplatform,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    ipidentifier::Ipplatform,
                    ipidentifier::Ipplatform,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Name of IP family."]
            #[inline(always)]
            pub fn ipname(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                ipidentifier::Ipname,
                ipidentifier::Ipname,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    ipidentifier::Ipname,
                    ipidentifier::Ipname,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Major IP Version Number."]
            #[inline(always)]
            pub fn ipvermajor(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Minor IP Version Number."]
            #[inline(always)]
            pub fn ipverminor(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "IP Maturity Status with Chip Integration Cycle targets (CIC).\nThis is independently set for each implementation type."]
            #[inline(always)]
            pub fn ipmaturity(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                ipidentifier::Ipmaturity,
                ipidentifier::Ipmaturity,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    ipidentifier::Ipmaturity,
                    ipidentifier::Ipmaturity,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Release ID.\nThis is independently set for each implementation type.\nThe value starts with 0 and is increased for every new release of a an IP project, which is defined by IPName, IPVERMAJOR and IPVERMINOR."]
            #[inline(always)]
            pub fn iprelease(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xff,
                1,
                0,
                u8,
                u8,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    20,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Implementation type."]
            #[inline(always)]
            pub fn ipimplementation(
                self,
            ) -> crate::common::RegisterField<
                28,
                0x1,
                1,
                0,
                ipidentifier::Ipimplementation,
                ipidentifier::Ipimplementation,
                Ipidentifier_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    28,
                    0x1,
                    1,
                    0,
                    ipidentifier::Ipimplementation,
                    ipidentifier::Ipimplementation,
                    Ipidentifier_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ipidentifier {
            #[inline(always)]
            fn default() -> Ipidentifier {
                <crate::RegValueT<Ipidentifier_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod ipidentifier {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ipplatform_SPEC;
            pub type Ipplatform = crate::EnumBitfieldStruct<u8, Ipplatform_SPEC>;
            impl Ipplatform {
                #[doc = "MXS22 Base Variant."]
                pub const MXS_22_S_22: Self = Self::new(0);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ipname_SPEC;
            pub type Ipname = crate::EnumBitfieldStruct<u8, Ipname_SPEC>;
            impl Ipname {
                #[doc = "Graphics Subsystem with Display Controller for Low Power applications."]
                pub const GFXSS: Self = Self::new(0);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ipmaturity_SPEC;
            pub type Ipmaturity = crate::EnumBitfieldStruct<u8, Ipmaturity_SPEC>;
            impl Ipmaturity {
                #[doc = "Undefined."]
                pub const NONE: Self = Self::new(0);

                #[doc = "Implementation incomplete (for CIC Physical Readiness Review)."]
                pub const CPR: Self = Self::new(1);

                #[doc = "Implementation complete (for CIC Mock Review)."]
                pub const CMR: Self = Self::new(2);

                #[doc = "Verification complete (for CIC Final Handoff Review)."]
                pub const CFR: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ipimplementation_SPEC;
            pub type Ipimplementation = crate::EnumBitfieldStruct<u8, Ipimplementation_SPEC>;
            impl Ipimplementation {
                #[doc = "Logic design for FPGA and ASIC synthesis."]
                pub const RTL: Self = Self::new(0);
            }
        }
    }

    #[doc = "Host Interface Registers"]
    #[non_exhaustive]
    pub struct _GfxssDcDcnano;

    #[doc = "Host Interface Registers"]
    pub type GfxssDcDcnano = &'static _GfxssDcDcnano;

    unsafe impl ::core::marker::Sync for _GfxssDcDcnano {}
    impl _GfxssDcDcnano {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Chip Revision Register.  Shows the revision for the chip in BCD.  This register has no set reset  value. It varies with the implementation. READ ONLY."]
        #[inline(always)]
        pub const fn gcregdcchiprev(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdcchiprev_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdcchiprev_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(0usize))
            }
        }

        #[doc = "Chip Date Register.  Shows the release date for the IP in YYYYMMDD (year, month. day) format.  This register has no set reset value.  It varies with the implementation. READ ONLY."]
        #[inline(always)]
        pub const fn gcregdcchipdate(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdcchipdate_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdcchipdate_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(4usize))
            }
        }

        #[doc = "Patch Revision Register.  Patch revision level for the chip. READ ONLY."]
        #[inline(always)]
        pub const fn gcregdcchippatchrev(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdcchippatchrev_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdcchippatchrev_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(8usize))
            }
        }

        #[doc = "Product Identification Register. READ ONLY."]
        #[inline(always)]
        pub const fn gcregdcproductid(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdcproductid_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdcproductid_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(12usize))
            }
        }

        #[doc = "Frame Buffer Configuration Register.  Frame Buffer and Timing control.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebufferconfig(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebufferconfig_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregframebufferconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(36usize))
            }
        }

        #[doc = "Frame Buffer Base Address Register.  Starting address of the frame buffer.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebufferaddress(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebufferaddress_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregframebufferaddress_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(40usize))
            }
        }

        #[doc = "Frame Buffer Stride Register.  Stride of the frame buffer in bytes.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebufferstride(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebufferstride_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregframebufferstride_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(44usize))
            }
        }

        #[doc = "Tile Input Configuration Register.  Tile input configuration.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdctileincfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdctileincfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdctileincfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(52usize))
            }
        }

        #[doc = "Frame Buffer Tiled UV Base Address Register.  UV frame buffer address when tile input.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdctileuvframebufferadr(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdctileuvframebufferadr_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregdctileuvframebufferadr_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(56usize))
            }
        }

        #[doc = "Frame Buffer Tiled UV Stride Register.  UV frame buffer stride when tile input  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdctileuvframebufferstr(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdctileuvframebufferstr_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregdctileuvframebufferstr_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(60usize))
            }
        }

        #[doc = "Framebuffer background color.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebufferbackground(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebufferbackground_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregframebufferbackground_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(88usize))
            }
        }

        #[doc = "Framebuffer Color Key Start Address Register.  Start of color key range of framebuffer.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebuffercolorkey(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebuffercolorkey_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregframebuffercolorkey_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(92usize))
            }
        }

        #[doc = "Framebuffer Color Key End Address Register.  End of color key range of framebuffer.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebuffercolorkeyhigh(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebuffercolorkeyhigh_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregframebuffercolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(96usize))
            }
        }

        #[doc = "Framebuffer Clear Value Register.  Clear value used when dcregFrameBufferConfig.Clear  is enabled, format is A8R8G8B8.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebufferclearvalue(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebufferclearvalue_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregframebufferclearvalue_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(100usize))
            }
        }

        #[doc = "Top left coordinate of panel pixel where the video should start.  Be aware there is no panning inside the video. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregvideotl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregvideotl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregvideotl_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(104usize))
            }
        }

        #[doc = "video size information. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregframebuffersize(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregframebuffersize_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregframebuffersize_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(108usize))
            }
        }

        #[doc = "Global alpha for the video.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregvideoglobalalpha(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregvideoglobalalpha_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregvideoglobalalpha_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(112usize))
            }
        }

        #[doc = "Set the video, overlay0, overlay1 order for blend. The 1st is the lowest layer, the 2nd is the middle layer, the 3rd is the highest layer. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregblendstackorder(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregblendstackorder_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregblendstackorder_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(116usize))
            }
        }

        #[doc = "Alpha Blending Configuration Register.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregvideoalphablendconfig(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregvideoalphablendconfig_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(120usize))
            }
        }

        #[doc = "Overlay Configuration Register.  Overlay control.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayconfig(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlayconfig_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(124usize))
            }
        }

        #[doc = "Starting address of the overlay. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayaddress(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlayaddress_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayaddress_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(128usize))
            }
        }

        #[doc = "Stride of the overlay in bytes. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaystride(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlaystride_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaystride_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(132usize))
            }
        }

        #[doc = "Tile Input Configuration Register.  Tile input configuration.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdcoverlaytileincfg(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdcoverlaytileincfg_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdcoverlaytileincfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(136usize))
            }
        }

        #[doc = "Starting address of the overlay UV. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdctileuvoverlayadr(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdctileuvoverlayadr_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdctileuvoverlayadr_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(140usize))
            }
        }

        #[doc = "Stride of the overlay UV in bytes. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdctileuvoverlaystr(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdctileuvoverlaystr_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdctileuvoverlaystr_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(144usize))
            }
        }

        #[doc = "Top left coordinate of panel pixel where the overlay should start.  Be aware there is no panning inside the overlay. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaytl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlaytl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaytl_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(148usize))
            }
        }

        #[doc = "overlay size information. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaysize(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlaysize_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaysize_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(152usize))
            }
        }

        #[doc = "Overlay Color Key Start Address Register.  Start of color key range for overlay.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaycolorkey(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlaycolorkey_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaycolorkey_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(156usize))
            }
        }

        #[doc = "Overlay Color Key End Address Register.  End of color key range for overlay.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaycolorkeyhigh(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlaycolorkeyhigh_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregoverlaycolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(160usize))
            }
        }

        #[doc = "Alpha Blending Configuration Register.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayalphablendconfig(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayalphablendconfig_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(164usize))
            }
        }

        #[doc = "Overlay global alpha value.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayglobalalpha(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayglobalalpha_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayglobalalpha_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(168usize))
            }
        }

        #[doc = "Overlay Clear Value Register.  Clear value used when dcregOverlayConfig.Clear  is enabled, Format is A8R8G8B8.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayclearvalue(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayclearvalue_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayclearvalue_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(172usize))
            }
        }

        #[doc = "Overlay Configuration Register.  Overlay control.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayconfig1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlayconfig1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayconfig1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(176usize))
            }
        }

        #[doc = "Starting address of the overlay. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayaddress1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayaddress1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayaddress1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(180usize))
            }
        }

        #[doc = "Stride of the overlay in bytes. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaystride1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlaystride1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaystride1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(184usize))
            }
        }

        #[doc = "Top left coordinate of panel pixel where the overlay should start.  Be aware there is no panning inside the overlay. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaytl1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlaytl1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaytl1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(188usize))
            }
        }

        #[doc = "overlay1 size information. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaysize1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregoverlaysize1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaysize1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(192usize))
            }
        }

        #[doc = "Overlay Color Key Start Address Register.  Start of color key range for overlay.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaycolorkey1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlaycolorkey1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlaycolorkey1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(196usize))
            }
        }

        #[doc = "Overlay Color Key End Address Register.  End of color key range for overlay.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlaycolorkeyhigh1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlaycolorkeyhigh1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregoverlaycolorkeyhigh1_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(200usize))
            }
        }

        #[doc = "Alpha Blending Configuration Register.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayalphablendconfig1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayalphablendconfig1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(204usize))
            }
        }

        #[doc = "Overlay global alpha value.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayglobalalpha1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayglobalalpha1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregoverlayglobalalpha1_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(208usize))
            }
        }

        #[doc = "Overlay Clear Value Register.  Clear value used when dcregOverlayConfig.Clear  is enabled, Format is A8R8G8B8.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregoverlayclearvalue1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregoverlayclearvalue1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregoverlayclearvalue1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(212usize))
            }
        }

        #[doc = "Dither Threshold Table Register."]
        #[inline(always)]
        pub const fn gcregdisplaydithertablelow(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdisplaydithertablelow_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(224usize))
            }
        }

        #[doc = "Dither Threshold Table Register."]
        #[inline(always)]
        pub const fn gcregdisplaydithertablehigh(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdisplaydithertablehigh_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(228usize))
            }
        }

        #[doc = "Panel Configuration Register."]
        #[inline(always)]
        pub const fn gcregpanelconfig(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregpanelconfig_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregpanelconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(232usize))
            }
        }

        #[doc = "Panel control Register."]
        #[inline(always)]
        pub const fn gcregpanelcontrol(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregpanelcontrol_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregpanelcontrol_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(236usize))
            }
        }

        #[doc = "Panel function Register. NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregpanelfunction(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregpanelfunction_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregpanelfunction_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(240usize))
            }
        }

        #[doc = "Register to trigger Display Controller."]
        #[inline(always)]
        pub const fn gcregpanelworking(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregpanelworking_SPEC, crate::common::W>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregpanelworking_SPEC, crate::common::W>::from_ptr(self._svd2pac_as_ptr().add(244usize))
            }
        }

        #[doc = "Register representing the Display Controller status. READ ONLY."]
        #[inline(always)]
        pub const fn gcregpanelstate(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregpanelstate_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregpanelstate_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(248usize))
            }
        }

        #[doc = "Horizontal Display Total and Visible Pixel Count Register.  Horizontal Total and Display End counters.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcreghdisplay(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcreghdisplay_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcreghdisplay_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(256usize))
            }
        }

        #[doc = "Horizontal Sync Counter Register.  Horizontal Sync counters.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcreghsync(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcreghsync_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcreghsync_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(260usize),
                )
            }
        }

        #[doc = "Vertical Total and Visible Pixel Count Register.  Vertical Total and Display End counters.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregvdisplay(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregvdisplay_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregvdisplay_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(272usize))
            }
        }

        #[doc = "Vertical Sync Counter Register.  Vertical Sync counters.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregvsync(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregvsync_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregvsync_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(276usize),
                )
            }
        }

        #[doc = "Display Current Location Register.  Current x,y location of display controller. READ ONLY."]
        #[inline(always)]
        pub const fn gcregdisplaycurrentlocation(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdisplaycurrentlocation_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregdisplaycurrentlocation_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(280usize))
            }
        }

        #[doc = "Gamma Index Register.  Index into gamma table.  See gcregGammaData for more  information."]
        #[inline(always)]
        pub const fn gcreggammaindex(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcreggammaindex_SPEC, crate::common::W>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcreggammaindex_SPEC, crate::common::W>::from_ptr(self._svd2pac_as_ptr().add(284usize))
            }
        }

        #[doc = "Gamma Data Register.  Translation values for the gamma table.  When this register  gets written, the data gets stored in the gamma table at the  index specified by the gcregGammaIndex register.  After the  register is written, the index gets incremented."]
        #[inline(always)]
        pub const fn gcreggammadata(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcreggammadata_SPEC, crate::common::W>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcreggammadata_SPEC, crate::common::W>::from_ptr(self._svd2pac_as_ptr().add(288usize))
            }
        }

        #[doc = "Cursor Configuration Register.  Configuration register for the cursor.  Double-buffered values in this register cannot be read  while a flip is in progress.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregcursorconfig(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregcursorconfig_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregcursorconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(292usize))
            }
        }

        #[doc = "Cursor Base Address Register.  Address of the cursor shape.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregcursoraddress(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregcursoraddress_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregcursoraddress_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(296usize))
            }
        }

        #[doc = "Cursor Location Register.  Location of the cursor on the owning display.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregcursorlocation(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregcursorlocation_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregcursorlocation_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(300usize))
            }
        }

        #[doc = "Cursor Background Color Register.  The background color for Masked cursors.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregcursorbackground(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregcursorbackground_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregcursorbackground_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(304usize))
            }
        }

        #[doc = "Cursor Foreground Color Register.  The foreground color for Masked cursors.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregcursorforeground(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregcursorforeground_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregcursorforeground_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(308usize))
            }
        }

        #[doc = "Display Interrupt Register.  This is the interrupt register for the Display.  This register will automatically clear after a read.  The interrupt bit is set when the current frame buffer  is used up. The interrupt signal will be pulled up only  when the interrupt enable bit in register  gcregDisplayIntrEnable is enabled. READ ONLY. When the access comes from a debugger (HMASTER\\[0\\] == 1), the clear by read function is disabled."]
        #[inline(always)]
        pub const fn gcregdisplayintr(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdisplayintr_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdisplayintr_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(312usize))
            }
        }

        #[doc = "Display Interrupt Enable Register.  The interrupt enable register for display_0 (and display_1  if present).  NOTE.. Interrupt enable for register gcregDisplayIntr.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdisplayintrenable(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdisplayintrenable_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdisplayintrenable_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(316usize))
            }
        }

        #[doc = "DBI Configuration Register.  Configuration register for DBI output."]
        #[inline(always)]
        pub const fn gcregdbiconfig(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdbiconfig_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdbiconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(320usize))
            }
        }

        #[doc = "DBI Reset Register.  Reset DBI interface to idle state. WRITE ONLY."]
        #[inline(always)]
        pub const fn gcregdbiifreset(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdbiifreset_SPEC, crate::common::W>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdbiifreset_SPEC, crate::common::W>::from_ptr(self._svd2pac_as_ptr().add(324usize))
            }
        }

        #[doc = "DBI Write AC Characteristics 1 Register.  DBI write AC characteristics definition register 1"]
        #[inline(always)]
        pub const fn gcregdbiwrchar1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdbiwrchar1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdbiwrchar1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(328usize))
            }
        }

        #[doc = "DBI Write AC Characteristics 2 Register.  DBI write AC characteristics definition register 2"]
        #[inline(always)]
        pub const fn gcregdbiwrchar2(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdbiwrchar2_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdbiwrchar2_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(332usize))
            }
        }

        #[doc = "DBI Command Control Register.  DBI Command in/out port. Writes to this register will send  command/data to the DBI port. WRITE ONLY."]
        #[inline(always)]
        pub const fn gcregdbicmd(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdbicmd_SPEC, crate::common::W>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdbicmd_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(336usize),
                )
            }
        }

        #[doc = "DPI Configuration Register.  The configuration register for DPI output.  NOTE.. This register is double buffered."]
        #[inline(always)]
        pub const fn gcregdpiconfig(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdpiconfig_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdpiconfig_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(340usize))
            }
        }

        #[doc = "DBI Type C Timing Control Register.  DBI Type C write timing definition."]
        #[inline(always)]
        pub const fn gcregdbitypeccfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdbitypeccfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdbitypeccfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(344usize))
            }
        }

        #[doc = "Display Controller Status Register. READ ONLY."]
        #[inline(always)]
        pub const fn gcregdcstatus(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdcstatus_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdcstatus_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(348usize))
            }
        }

        #[doc = "Endian control."]
        #[inline(always)]
        pub const fn gcregsrcconfigendian(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregsrcconfigendian_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregsrcconfigendian_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(352usize))
            }
        }

        #[doc = "Soft reset. WRITE ONLY."]
        #[inline(always)]
        pub const fn gcregsoftreset(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregsoftreset_SPEC, crate::common::W>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregsoftreset_SPEC, crate::common::W>::from_ptr(self._svd2pac_as_ptr().add(356usize))
            }
        }

        #[doc = "Control register."]
        #[inline(always)]
        pub const fn gcregdccontrol(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdccontrol_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdccontrol_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(360usize))
            }
        }

        #[doc = "Timing control register."]
        #[inline(always)]
        pub const fn gcregregistertimingcontrol(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregregistertimingcontrol_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(364usize))
            }
        }

        #[doc = "Debug Counter Select Register."]
        #[inline(always)]
        pub const fn gcregdebugcounterselect(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugcounterselect_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugcounterselect_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(368usize))
            }
        }

        #[doc = "Debug Counter Value Register.  Debug Counter Value as specified in gcregDebugCounterSelect. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugcountervalue(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugcountervalue_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugcountervalue_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(372usize))
            }
        }

        #[doc = "Layer clock gater Register. disable video/overlay0/overlay1 clock gater"]
        #[inline(always)]
        pub const fn gcreglayerclockgate(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcreglayerclockgate_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcreglayerclockgate_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(416usize))
            }
        }

        #[doc = "debug registers.. count video current frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotvideoreq(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotvideoreq_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotvideoreq_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(420usize))
            }
        }

        #[doc = "debug registers.. count video last frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstvideoreq(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstvideoreq_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstvideoreq_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(424usize))
            }
        }

        #[doc = "debug registers.. count video current frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotvideorrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotvideorrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotvideorrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(428usize))
            }
        }

        #[doc = "debug registers.. count video last frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstvideorrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstvideorrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstvideorrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(432usize))
            }
        }

        #[doc = "debug registers.. count overlay0 current frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotoverlay0req(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotoverlay0Req_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotoverlay0Req_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(436usize))
            }
        }

        #[doc = "debug registers.. count overlay0 last frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstoverlay0req(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstoverlay0Req_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstoverlay0Req_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(440usize))
            }
        }

        #[doc = "debug registers.. count overlay0 current frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotoverlay0rrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotoverlay0Rrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotoverlay0Rrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(444usize))
            }
        }

        #[doc = "debug registers.. count overlay0 last frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstoverlay0rrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstoverlay0Rrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstoverlay0Rrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(448usize))
            }
        }

        #[doc = "debug registers.. count overlay1 current frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotoverlay1req(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotoverlay1Req_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotoverlay1Req_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(452usize))
            }
        }

        #[doc = "debug registers.. count overlay1 last frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstoverlay1req(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstoverlay1Req_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstoverlay1Req_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(456usize))
            }
        }

        #[doc = "debug registers.. count overlay1 current frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotoverlay1rrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotoverlay1Rrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotoverlay1Rrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(460usize))
            }
        }

        #[doc = "debug registers.. count overlay1 last frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstoverlay1rrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstoverlay1Rrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstoverlay1Rrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(464usize))
            }
        }

        #[doc = "debug registers.. count cursor current frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotcursorreq(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotcursorreq_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotcursorreq_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(468usize))
            }
        }

        #[doc = "debug registers.. count cursor last frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstcursorreq(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstcursorreq_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstcursorreq_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(472usize))
            }
        }

        #[doc = "debug registers.. count cursor current frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotcursorrrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugtotcursorrrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotcursorrrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(476usize))
            }
        }

        #[doc = "debug registers.. count cursor last frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstcursorrrb(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebuglstcursorrrb_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstcursorrrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(480usize))
            }
        }

        #[doc = "debug registers.. count DC current frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotdcreq(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdebugtotdcreq_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotdcreq_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(484usize))
            }
        }

        #[doc = "debug registers.. count DC last frame number of requested burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstdcreq(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdebuglstdcreq_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstdcreq_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(488usize))
            }
        }

        #[doc = "debug registers.. count DC current frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugtotdcrrb(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdebugtotdcrrb_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebugtotdcrrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(492usize))
            }
        }

        #[doc = "debug registers.. count DC last frame number of returned burst. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebuglstdcrrb(
            &self,
        ) -> &'static crate::common::Reg<gfxss_dc_dcnano::Gcregdebuglstdcrrb_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_dc_dcnano::Gcregdebuglstdcrrb_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(496usize))
            }
        }

        #[doc = "debug registers. READ ONLY"]
        #[inline(always)]
        pub const fn gcregdebugframeandmisflag(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_dc_dcnano::Gcregdebugframeandmisflag_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_dc_dcnano::Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(500usize))
            }
        }
    }

    unsafe impl AsPtr for _GfxssDcDcnano {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod gfxss_dc_dcnano {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdcchiprev_SPEC;
        impl crate::sealed::RegSpec for Gcregdcchiprev_SPEC {
            type DataType = u32;
        }

        #[doc = "Chip Revision Register.  Shows the revision for the chip in BCD.  This register has no set reset  value. It varies with the implementation. READ ONLY."]
        pub type Gcregdcchiprev = crate::RegValueT<Gcregdcchiprev_SPEC>;

        impl Gcregdcchiprev {
            #[doc = "Revision. The reset value for this field is subject to change and may be ignored during test."]
            #[inline(always)]
            pub fn gcregdcchiprev_rev(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdcchiprev_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdcchiprev_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdcchiprev {
            #[inline(always)]
            fn default() -> Gcregdcchiprev {
                <crate::RegValueT<Gcregdcchiprev_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdcchipdate_SPEC;
        impl crate::sealed::RegSpec for Gcregdcchipdate_SPEC {
            type DataType = u32;
        }

        #[doc = "Chip Date Register.  Shows the release date for the IP in YYYYMMDD (year, month. day) format.  This register has no set reset value.  It varies with the implementation. READ ONLY."]
        pub type Gcregdcchipdate = crate::RegValueT<Gcregdcchipdate_SPEC>;

        impl Gcregdcchipdate {
            #[doc = "Date. The reset value for this field changes per release and may be ignored during test. You can read the accurate value from the RTL file because the actual value may be later than the document release time."]
            #[inline(always)]
            pub fn gcregdcchipdate_date(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdcchipdate_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdcchipdate_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdcchipdate {
            #[inline(always)]
            fn default() -> Gcregdcchipdate {
                <crate::RegValueT<Gcregdcchipdate_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdcchippatchrev_SPEC;
        impl crate::sealed::RegSpec for Gcregdcchippatchrev_SPEC {
            type DataType = u32;
        }

        #[doc = "Patch Revision Register.  Patch revision level for the chip. READ ONLY."]
        pub type Gcregdcchippatchrev = crate::RegValueT<Gcregdcchippatchrev_SPEC>;

        impl Gcregdcchippatchrev {
            #[doc = "Patch revision.  The reset value for this field changes per release and may be ignored during test. You can read the accurate value from the RTL file because the actual value may be later than the document release time."]
            #[inline(always)]
            pub fn gcregdcchippatchrev_patch_rev(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdcchippatchrev_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdcchippatchrev_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdcchippatchrev {
            #[inline(always)]
            fn default() -> Gcregdcchippatchrev {
                <crate::RegValueT<Gcregdcchippatchrev_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdcproductid_SPEC;
        impl crate::sealed::RegSpec for Gcregdcproductid_SPEC {
            type DataType = u32;
        }

        #[doc = "Product Identification Register. READ ONLY."]
        pub type Gcregdcproductid = crate::RegValueT<Gcregdcproductid_SPEC>;

        impl Gcregdcproductid {
            #[doc = "Product ID.  Bits 3:0 contain Product GRADE_LEVEL. 1 indicates level is Nano.  Bits 23:4 contain Product NUM, product number. None for DCNano; 8000 for DC8000 Series.  Bits 27:24 contain Product TYPE. 2 indicates Display Controller."]
            #[inline(always)]
            pub fn gcregdcproductid_product_id(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdcproductid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdcproductid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdcproductid {
            #[inline(always)]
            fn default() -> Gcregdcproductid {
                <crate::RegValueT<Gcregdcproductid_SPEC> as RegisterValue<_>>::new(34078721)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebufferconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregframebufferconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "Frame Buffer Configuration Register.  Frame Buffer and Timing control.  NOTE.. This register is double buffered."]
        pub type Gcregframebufferconfig = crate::RegValueT<Gcregframebufferconfig_SPEC>;

        impl Gcregframebufferconfig {
            #[doc = "The format of the frame buffer.  None means there is no  frame buffer and the display controller will not produce  any output. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferconfig_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                gcregframebufferconfig::GcregframebufferconfigFormat,
                gcregframebufferconfig::GcregframebufferconfigFormat,
                Gcregframebufferconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    gcregframebufferconfig::GcregframebufferconfigFormat,
                    gcregframebufferconfig::GcregframebufferconfigFormat,
                    Gcregframebufferconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable this layer or disable this layer. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferconfig_enable(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1,
                1,
                0,
                gcregframebufferconfig::GcregframebufferconfigEnable,
                gcregframebufferconfig::GcregframebufferconfigEnable,
                Gcregframebufferconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1,
                    1,
                    0,
                    gcregframebufferconfig::GcregframebufferconfigEnable,
                    gcregframebufferconfig::GcregframebufferconfigEnable,
                    Gcregframebufferconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable clear. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferconfig_clear_en(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                gcregframebufferconfig::GcregframebufferconfigClearEn,
                gcregframebufferconfig::GcregframebufferconfigClearEn,
                Gcregframebufferconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    gcregframebufferconfig::GcregframebufferconfigClearEn,
                    gcregframebufferconfig::GcregframebufferconfigClearEn,
                    Gcregframebufferconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable color key. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferconfig_color_key_en(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x1,
                1,
                0,
                gcregframebufferconfig::GcregframebufferconfigColorKeyEn,
                gcregframebufferconfig::GcregframebufferconfigColorKeyEn,
                Gcregframebufferconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    10,
                    0x1,
                    1,
                    0,
                    gcregframebufferconfig::GcregframebufferconfigColorKeyEn,
                    gcregframebufferconfig::GcregframebufferconfigColorKeyEn,
                    Gcregframebufferconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferconfig_swizzle(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x3,
                1,
                0,
                gcregframebufferconfig::GcregframebufferconfigSwizzle,
                gcregframebufferconfig::GcregframebufferconfigSwizzle,
                Gcregframebufferconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    17,
                    0x3,
                    1,
                    0,
                    gcregframebufferconfig::GcregframebufferconfigSwizzle,
                    gcregframebufferconfig::GcregframebufferconfigSwizzle,
                    Gcregframebufferconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferconfig_uv_swizzle(
                self,
            ) -> crate::common::RegisterFieldBool<
                19,
                1,
                0,
                Gcregframebufferconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    19,
                    1,
                    0,
                    Gcregframebufferconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebufferconfig {
            #[inline(always)]
            fn default() -> Gcregframebufferconfig {
                <crate::RegValueT<Gcregframebufferconfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregframebufferconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregframebufferconfigFormat_SPEC;
            pub type GcregframebufferconfigFormat =
                crate::EnumBitfieldStruct<u8, GcregframebufferconfigFormat_SPEC>;
            impl GcregframebufferconfigFormat {
                #[doc = "(none)"]
                pub const NONE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const A_4_R_4_G_4_B_4: Self = Self::new(1);

                #[doc = "(none)"]
                pub const A_1_R_5_G_5_B_5: Self = Self::new(2);

                #[doc = "(none)"]
                pub const R_5_G_6_B_5: Self = Self::new(3);

                #[doc = "(none)"]
                pub const A_8_R_8_G_8_B_8: Self = Self::new(4);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregframebufferconfigEnable_SPEC;
            pub type GcregframebufferconfigEnable =
                crate::EnumBitfieldStruct<u8, GcregframebufferconfigEnable_SPEC>;
            impl GcregframebufferconfigEnable {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregframebufferconfigClearEn_SPEC;
            pub type GcregframebufferconfigClearEn =
                crate::EnumBitfieldStruct<u8, GcregframebufferconfigClearEn_SPEC>;
            impl GcregframebufferconfigClearEn {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregframebufferconfigColorKeyEn_SPEC;
            pub type GcregframebufferconfigColorKeyEn =
                crate::EnumBitfieldStruct<u8, GcregframebufferconfigColorKeyEn_SPEC>;
            impl GcregframebufferconfigColorKeyEn {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregframebufferconfigSwizzle_SPEC;
            pub type GcregframebufferconfigSwizzle =
                crate::EnumBitfieldStruct<u8, GcregframebufferconfigSwizzle_SPEC>;
            impl GcregframebufferconfigSwizzle {
                #[doc = "(none)"]
                pub const ARGB: Self = Self::new(0);

                #[doc = "(none)"]
                pub const RGBA: Self = Self::new(1);

                #[doc = "(none)"]
                pub const ABGR: Self = Self::new(2);

                #[doc = "(none)"]
                pub const BGRA: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebufferaddress_SPEC;
        impl crate::sealed::RegSpec for Gcregframebufferaddress_SPEC {
            type DataType = u32;
        }

        #[doc = "Frame Buffer Base Address Register.  Starting address of the frame buffer.  NOTE.. This register is double buffered."]
        pub type Gcregframebufferaddress = crate::RegValueT<Gcregframebufferaddress_SPEC>;

        impl Gcregframebufferaddress {
            #[doc = "32 bit address."]
            #[inline(always)]
            pub fn gcregframebufferaddress_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregframebufferaddress_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregframebufferaddress_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebufferaddress {
            #[inline(always)]
            fn default() -> Gcregframebufferaddress {
                <crate::RegValueT<Gcregframebufferaddress_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebufferstride_SPEC;
        impl crate::sealed::RegSpec for Gcregframebufferstride_SPEC {
            type DataType = u32;
        }

        #[doc = "Frame Buffer Stride Register.  Stride of the frame buffer in bytes.  NOTE.. This register is double buffered."]
        pub type Gcregframebufferstride = crate::RegValueT<Gcregframebufferstride_SPEC>;

        impl Gcregframebufferstride {
            #[doc = "Number of bytes from start of one line to next line.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferstride_stride(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1ffff,
                1,
                0,
                u32,
                u32,
                Gcregframebufferstride_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregframebufferstride_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebufferstride {
            #[inline(always)]
            fn default() -> Gcregframebufferstride {
                <crate::RegValueT<Gcregframebufferstride_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdctileincfg_SPEC;
        impl crate::sealed::RegSpec for Gcregdctileincfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Tile Input Configuration Register.  Tile input configuration.  NOTE.. This register is double buffered."]
        pub type Gcregdctileincfg = crate::RegValueT<Gcregdctileincfg_SPEC>;

        impl Gcregdctileincfg {
            #[doc = "Tile input data format 0 means non-tile input.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdctileincfg_tile_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                gcregdctileincfg::GcregdctileincfgTileFormat,
                gcregdctileincfg::GcregdctileincfgTileFormat,
                Gcregdctileincfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    gcregdctileincfg::GcregdctileincfgTileFormat,
                    gcregdctileincfg::GcregdctileincfgTileFormat,
                    Gcregdctileincfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "YUV standard select.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdctileincfg_yuv_standard(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x1,
                1,
                0,
                gcregdctileincfg::GcregdctileincfgYuvStandard,
                gcregdctileincfg::GcregdctileincfgYuvStandard,
                Gcregdctileincfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x1,
                    1,
                    0,
                    gcregdctileincfg::GcregdctileincfgYuvStandard,
                    gcregdctileincfg::GcregdctileincfgYuvStandard,
                    Gcregdctileincfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdctileincfg {
            #[inline(always)]
            fn default() -> Gcregdctileincfg {
                <crate::RegValueT<Gcregdctileincfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregdctileincfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdctileincfgTileFormat_SPEC;
            pub type GcregdctileincfgTileFormat =
                crate::EnumBitfieldStruct<u8, GcregdctileincfgTileFormat_SPEC>;
            impl GcregdctileincfgTileFormat {
                #[doc = "(none)"]
                pub const NONE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ARGB_8888: Self = Self::new(1);

                #[doc = "(none)"]
                pub const YUY_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const NV_12: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdctileincfgYuvStandard_SPEC;
            pub type GcregdctileincfgYuvStandard =
                crate::EnumBitfieldStruct<u8, GcregdctileincfgYuvStandard_SPEC>;
            impl GcregdctileincfgYuvStandard {
                #[doc = "(none)"]
                pub const BT_601: Self = Self::new(0);

                #[doc = "(none)"]
                pub const BT_709: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdctileuvframebufferadr_SPEC;
        impl crate::sealed::RegSpec for Gcregdctileuvframebufferadr_SPEC {
            type DataType = u32;
        }

        #[doc = "Frame Buffer Tiled UV Base Address Register.  UV frame buffer address when tile input.  NOTE.. This register is double buffered."]
        pub type Gcregdctileuvframebufferadr = crate::RegValueT<Gcregdctileuvframebufferadr_SPEC>;

        impl Gcregdctileuvframebufferadr {
            #[doc = "UV frame buffer address when tile input NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdctileuvframebufferadr_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdctileuvframebufferadr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdctileuvframebufferadr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdctileuvframebufferadr {
            #[inline(always)]
            fn default() -> Gcregdctileuvframebufferadr {
                <crate::RegValueT<Gcregdctileuvframebufferadr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdctileuvframebufferstr_SPEC;
        impl crate::sealed::RegSpec for Gcregdctileuvframebufferstr_SPEC {
            type DataType = u32;
        }

        #[doc = "Frame Buffer Tiled UV Stride Register.  UV frame buffer stride when tile input  NOTE.. This register is double buffered."]
        pub type Gcregdctileuvframebufferstr = crate::RegValueT<Gcregdctileuvframebufferstr_SPEC>;

        impl Gcregdctileuvframebufferstr {
            #[doc = "UV frame buffer stride when tile input NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdctileuvframebufferstr_stride(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Gcregdctileuvframebufferstr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdctileuvframebufferstr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdctileuvframebufferstr {
            #[inline(always)]
            fn default() -> Gcregdctileuvframebufferstr {
                <crate::RegValueT<Gcregdctileuvframebufferstr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebufferbackground_SPEC;
        impl crate::sealed::RegSpec for Gcregframebufferbackground_SPEC {
            type DataType = u32;
        }

        #[doc = "Framebuffer background color.  NOTE.. This register is double buffered."]
        pub type Gcregframebufferbackground = crate::RegValueT<Gcregframebufferbackground_SPEC>;

        impl Gcregframebufferbackground {
            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferbackground_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferbackground_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferbackground_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebufferbackground_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebufferbackground {
            #[inline(always)]
            fn default() -> Gcregframebufferbackground {
                <crate::RegValueT<Gcregframebufferbackground_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebuffercolorkey_SPEC;
        impl crate::sealed::RegSpec for Gcregframebuffercolorkey_SPEC {
            type DataType = u32;
        }

        #[doc = "Framebuffer Color Key Start Address Register.  Start of color key range of framebuffer.  NOTE.. This register is double buffered."]
        pub type Gcregframebuffercolorkey = crate::RegValueT<Gcregframebuffercolorkey_SPEC>;

        impl Gcregframebuffercolorkey {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregframebuffercolorkey_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregframebuffercolorkey_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregframebuffercolorkey_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregframebuffercolorkey_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebuffercolorkey {
            #[inline(always)]
            fn default() -> Gcregframebuffercolorkey {
                <crate::RegValueT<Gcregframebuffercolorkey_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebuffercolorkeyhigh_SPEC;
        impl crate::sealed::RegSpec for Gcregframebuffercolorkeyhigh_SPEC {
            type DataType = u32;
        }

        #[doc = "Framebuffer Color Key End Address Register.  End of color key range of framebuffer.  NOTE.. This register is double buffered."]
        pub type Gcregframebuffercolorkeyhigh = crate::RegValueT<Gcregframebuffercolorkeyhigh_SPEC>;

        impl Gcregframebuffercolorkeyhigh {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregframebuffercolorkeyhigh_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregframebuffercolorkeyhigh_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregframebuffercolorkeyhigh_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregframebuffercolorkeyhigh_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebuffercolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebuffercolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebuffercolorkeyhigh {
            #[inline(always)]
            fn default() -> Gcregframebuffercolorkeyhigh {
                <crate::RegValueT<Gcregframebuffercolorkeyhigh_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebufferclearvalue_SPEC;
        impl crate::sealed::RegSpec for Gcregframebufferclearvalue_SPEC {
            type DataType = u32;
        }

        #[doc = "Framebuffer Clear Value Register.  Clear value used when dcregFrameBufferConfig.Clear  is enabled, format is A8R8G8B8.  NOTE.. This register is double buffered."]
        pub type Gcregframebufferclearvalue = crate::RegValueT<Gcregframebufferclearvalue_SPEC>;

        impl Gcregframebufferclearvalue {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregframebufferclearvalue_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregframebufferclearvalue_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregframebufferclearvalue_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregframebufferclearvalue_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregframebufferclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregframebufferclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebufferclearvalue {
            #[inline(always)]
            fn default() -> Gcregframebufferclearvalue {
                <crate::RegValueT<Gcregframebufferclearvalue_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregvideotl_SPEC;
        impl crate::sealed::RegSpec for Gcregvideotl_SPEC {
            type DataType = u32;
        }

        #[doc = "Top left coordinate of panel pixel where the video should start.  Be aware there is no panning inside the video. NOTE.. This register is double buffered."]
        pub type Gcregvideotl = crate::RegValueT<Gcregvideotl_SPEC>;

        impl Gcregvideotl {
            #[doc = "Left boundary of video window. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvideotl_x(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregvideotl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregvideotl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Top boundary of video window. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvideotl_y(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregvideotl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregvideotl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregvideotl {
            #[inline(always)]
            fn default() -> Gcregvideotl {
                <crate::RegValueT<Gcregvideotl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregframebuffersize_SPEC;
        impl crate::sealed::RegSpec for Gcregframebuffersize_SPEC {
            type DataType = u32;
        }

        #[doc = "video size information. NOTE.. This register is double buffered."]
        pub type Gcregframebuffersize = crate::RegValueT<Gcregframebuffersize_SPEC>;

        impl Gcregframebuffersize {
            #[doc = "video width. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebuffersize_width(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregframebuffersize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregframebuffersize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "video height. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregframebuffersize_height(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregframebuffersize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregframebuffersize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregframebuffersize {
            #[inline(always)]
            fn default() -> Gcregframebuffersize {
                <crate::RegValueT<Gcregframebuffersize_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregvideoglobalalpha_SPEC;
        impl crate::sealed::RegSpec for Gcregvideoglobalalpha_SPEC {
            type DataType = u32;
        }

        #[doc = "Global alpha for the video.  NOTE.. This register is double buffered."]
        pub type Gcregvideoglobalalpha = crate::RegValueT<Gcregvideoglobalalpha_SPEC>;

        impl Gcregvideoglobalalpha {
            #[doc = "Source alpha for video. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvideoglobalalpha_src_alpha(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregvideoglobalalpha_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregvideoglobalalpha_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Destination alpha for video.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvideoglobalalpha_dst_alpha(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregvideoglobalalpha_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregvideoglobalalpha_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregvideoglobalalpha {
            #[inline(always)]
            fn default() -> Gcregvideoglobalalpha {
                <crate::RegValueT<Gcregvideoglobalalpha_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregblendstackorder_SPEC;
        impl crate::sealed::RegSpec for Gcregblendstackorder_SPEC {
            type DataType = u32;
        }

        #[doc = "Set the video, overlay0, overlay1 order for blend. The 1st is the lowest layer, the 2nd is the middle layer, the 3rd is the highest layer. NOTE.. This register is double buffered."]
        pub type Gcregblendstackorder = crate::RegValueT<Gcregblendstackorder_SPEC>;

        impl Gcregblendstackorder {
            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregblendstackorder_order(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                gcregblendstackorder::GcregblendstackorderOrder,
                gcregblendstackorder::GcregblendstackorderOrder,
                Gcregblendstackorder_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    gcregblendstackorder::GcregblendstackorderOrder,
                    gcregblendstackorder::GcregblendstackorderOrder,
                    Gcregblendstackorder_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregblendstackorder {
            #[inline(always)]
            fn default() -> Gcregblendstackorder {
                <crate::RegValueT<Gcregblendstackorder_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregblendstackorder {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregblendstackorderOrder_SPEC;
            pub type GcregblendstackorderOrder =
                crate::EnumBitfieldStruct<u8, GcregblendstackorderOrder_SPEC>;
            impl GcregblendstackorderOrder {
                #[doc = "(none)"]
                pub const VIDEO_OVERLAY_0_OVERLAY_1: Self = Self::new(0);

                #[doc = "(none)"]
                pub const VIDEO_OVERLAY_1_OVERLAY_0: Self = Self::new(1);

                #[doc = "(none)"]
                pub const OVERLAY_0_VIDEO_OVERLAY_1: Self = Self::new(2);

                #[doc = "(none)"]
                pub const OVERLAY_0_OVERLAY_1_VIDEO: Self = Self::new(3);

                #[doc = "(none)"]
                pub const OVERLAY_1_VIDEO_OVERLAY_0: Self = Self::new(4);

                #[doc = "(none)"]
                pub const OVERLAY_1_OVERLAY_0_VIDEO: Self = Self::new(5);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregvideoalphablendconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregvideoalphablendconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "Alpha Blending Configuration Register.  NOTE.. This register is double buffered."]
        pub type Gcregvideoalphablendconfig = crate::RegValueT<Gcregvideoalphablendconfig_SPEC>;

        impl Gcregvideoalphablendconfig {
            #[doc = "Enable or disable alpha blending."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_alpha_blend(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigAlphaBlend,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigAlphaBlend,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigAlphaBlend,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigAlphaBlend,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Set alpha source mode."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_src_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaMode,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaMode,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaMode,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaMode,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Set source global alpha mode."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_src_global_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x3,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcGlobalAlphaMode,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcGlobalAlphaMode,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x3,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcGlobalAlphaMode,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcGlobalAlphaMode,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Control the source blending factor generation."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_src_blending_mode(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcBlendingMode,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcBlendingMode,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcBlendingMode,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcBlendingMode,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Src Blending factor is calculated from Src alpha."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_src_alpha_factor(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaFactor,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaFactor,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaFactor,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigSrcAlphaFactor,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Set destination alpha mode."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_dst_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x1,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaMode,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaMode,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    9,
                    0x1,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaMode,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaMode,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Set destination global alpha mode."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_dst_global_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstGlobalAlphaMode,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstGlobalAlphaMode,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstGlobalAlphaMode,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstGlobalAlphaMode,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Control the destination blending factor generation."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_dst_blending_mode(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x3,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstBlendingMode,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstBlendingMode,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    13,
                    0x3,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstBlendingMode,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstBlendingMode,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Destination blending factor is calculated from Dst alpha."]
            #[inline(always)]
            pub fn gcregvideoalphablendconfig_dst_alpha_factor(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1,
                1,
                0,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaFactor,
                gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaFactor,
                Gcregvideoalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1,
                    1,
                    0,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaFactor,
                    gcregvideoalphablendconfig::GcregvideoalphablendconfigDstAlphaFactor,
                    Gcregvideoalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregvideoalphablendconfig {
            #[inline(always)]
            fn default() -> Gcregvideoalphablendconfig {
                <crate::RegValueT<Gcregvideoalphablendconfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregvideoalphablendconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigAlphaBlend_SPEC;
            pub type GcregvideoalphablendconfigAlphaBlend =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigAlphaBlend_SPEC>;
            impl GcregvideoalphablendconfigAlphaBlend {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigSrcAlphaMode_SPEC;
            pub type GcregvideoalphablendconfigSrcAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigSrcAlphaMode_SPEC>;
            impl GcregvideoalphablendconfigSrcAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigSrcGlobalAlphaMode_SPEC;
            pub type GcregvideoalphablendconfigSrcGlobalAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigSrcGlobalAlphaMode_SPEC>;
            impl GcregvideoalphablendconfigSrcGlobalAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const GLOBAL: Self = Self::new(1);

                #[doc = "(none)"]
                pub const SCALED: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigSrcBlendingMode_SPEC;
            pub type GcregvideoalphablendconfigSrcBlendingMode =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigSrcBlendingMode_SPEC>;
            impl GcregvideoalphablendconfigSrcBlendingMode {
                #[doc = "(none)"]
                pub const ZERO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ONE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigSrcAlphaFactor_SPEC;
            pub type GcregvideoalphablendconfigSrcAlphaFactor =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigSrcAlphaFactor_SPEC>;
            impl GcregvideoalphablendconfigSrcAlphaFactor {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigDstAlphaMode_SPEC;
            pub type GcregvideoalphablendconfigDstAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigDstAlphaMode_SPEC>;
            impl GcregvideoalphablendconfigDstAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigDstGlobalAlphaMode_SPEC;
            pub type GcregvideoalphablendconfigDstGlobalAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigDstGlobalAlphaMode_SPEC>;
            impl GcregvideoalphablendconfigDstGlobalAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const GLOBAL: Self = Self::new(1);

                #[doc = "(none)"]
                pub const SCALED: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigDstBlendingMode_SPEC;
            pub type GcregvideoalphablendconfigDstBlendingMode =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigDstBlendingMode_SPEC>;
            impl GcregvideoalphablendconfigDstBlendingMode {
                #[doc = "(none)"]
                pub const ZERO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ONE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvideoalphablendconfigDstAlphaFactor_SPEC;
            pub type GcregvideoalphablendconfigDstAlphaFactor =
                crate::EnumBitfieldStruct<u8, GcregvideoalphablendconfigDstAlphaFactor_SPEC>;
            impl GcregvideoalphablendconfigDstAlphaFactor {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Configuration Register.  Overlay control.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayconfig = crate::RegValueT<Gcregoverlayconfig_SPEC>;

        impl Gcregoverlayconfig {
            #[doc = "The format of the overlay. None means there is no  overlay. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                gcregoverlayconfig::GcregoverlayconfigFormat,
                gcregoverlayconfig::GcregoverlayconfigFormat,
                Gcregoverlayconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    gcregoverlayconfig::GcregoverlayconfigFormat,
                    gcregoverlayconfig::GcregoverlayconfigFormat,
                    Gcregoverlayconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable this overlay layer.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig_enable(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1,
                1,
                0,
                gcregoverlayconfig::GcregoverlayconfigEnable,
                gcregoverlayconfig::GcregoverlayconfigEnable,
                Gcregoverlayconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1,
                    1,
                    0,
                    gcregoverlayconfig::GcregoverlayconfigEnable,
                    gcregoverlayconfig::GcregoverlayconfigEnable,
                    Gcregoverlayconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable clear. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig_clear_en(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                gcregoverlayconfig::GcregoverlayconfigClearEn,
                gcregoverlayconfig::GcregoverlayconfigClearEn,
                Gcregoverlayconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    gcregoverlayconfig::GcregoverlayconfigClearEn,
                    gcregoverlayconfig::GcregoverlayconfigClearEn,
                    Gcregoverlayconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig_swizzle(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x3,
                1,
                0,
                gcregoverlayconfig::GcregoverlayconfigSwizzle,
                gcregoverlayconfig::GcregoverlayconfigSwizzle,
                Gcregoverlayconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    17,
                    0x3,
                    1,
                    0,
                    gcregoverlayconfig::GcregoverlayconfigSwizzle,
                    gcregoverlayconfig::GcregoverlayconfigSwizzle,
                    Gcregoverlayconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig_uv_swizzle(
                self,
            ) -> crate::common::RegisterFieldBool<
                19,
                1,
                0,
                Gcregoverlayconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    19,
                    1,
                    0,
                    Gcregoverlayconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable color key. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig_color_key_en(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x1,
                1,
                0,
                gcregoverlayconfig::GcregoverlayconfigColorKeyEn,
                gcregoverlayconfig::GcregoverlayconfigColorKeyEn,
                Gcregoverlayconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x1,
                    1,
                    0,
                    gcregoverlayconfig::GcregoverlayconfigColorKeyEn,
                    gcregoverlayconfig::GcregoverlayconfigColorKeyEn,
                    Gcregoverlayconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayconfig {
            #[inline(always)]
            fn default() -> Gcregoverlayconfig {
                <crate::RegValueT<Gcregoverlayconfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregoverlayconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayconfigFormat_SPEC;
            pub type GcregoverlayconfigFormat =
                crate::EnumBitfieldStruct<u8, GcregoverlayconfigFormat_SPEC>;
            impl GcregoverlayconfigFormat {
                #[doc = "(none)"]
                pub const NONE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const A_4_R_4_G_4_B_4: Self = Self::new(1);

                #[doc = "(none)"]
                pub const A_1_R_5_G_5_B_5: Self = Self::new(2);

                #[doc = "(none)"]
                pub const R_5_G_6_B_5: Self = Self::new(3);

                #[doc = "(none)"]
                pub const A_8_R_8_G_8_B_8: Self = Self::new(4);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayconfigEnable_SPEC;
            pub type GcregoverlayconfigEnable =
                crate::EnumBitfieldStruct<u8, GcregoverlayconfigEnable_SPEC>;
            impl GcregoverlayconfigEnable {
                #[doc = "(none)"]
                pub const DISABLE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLE: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayconfigClearEn_SPEC;
            pub type GcregoverlayconfigClearEn =
                crate::EnumBitfieldStruct<u8, GcregoverlayconfigClearEn_SPEC>;
            impl GcregoverlayconfigClearEn {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayconfigSwizzle_SPEC;
            pub type GcregoverlayconfigSwizzle =
                crate::EnumBitfieldStruct<u8, GcregoverlayconfigSwizzle_SPEC>;
            impl GcregoverlayconfigSwizzle {
                #[doc = "(none)"]
                pub const ARGB: Self = Self::new(0);

                #[doc = "(none)"]
                pub const RGBA: Self = Self::new(1);

                #[doc = "(none)"]
                pub const ABGR: Self = Self::new(2);

                #[doc = "(none)"]
                pub const BGRA: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayconfigColorKeyEn_SPEC;
            pub type GcregoverlayconfigColorKeyEn =
                crate::EnumBitfieldStruct<u8, GcregoverlayconfigColorKeyEn_SPEC>;
            impl GcregoverlayconfigColorKeyEn {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayaddress_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayaddress_SPEC {
            type DataType = u32;
        }

        #[doc = "Starting address of the overlay. NOTE.. This register is double buffered."]
        pub type Gcregoverlayaddress = crate::RegValueT<Gcregoverlayaddress_SPEC>;

        impl Gcregoverlayaddress {
            #[doc = "32 bit address."]
            #[inline(always)]
            pub fn gcregoverlayaddress_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregoverlayaddress_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregoverlayaddress_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayaddress {
            #[inline(always)]
            fn default() -> Gcregoverlayaddress {
                <crate::RegValueT<Gcregoverlayaddress_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaystride_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaystride_SPEC {
            type DataType = u32;
        }

        #[doc = "Stride of the overlay in bytes. NOTE.. This register is double buffered."]
        pub type Gcregoverlaystride = crate::RegValueT<Gcregoverlaystride_SPEC>;

        impl Gcregoverlaystride {
            #[doc = "Number of bytes from start of one line to next line."]
            #[inline(always)]
            pub fn gcregoverlaystride_stride(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1ffff,
                1,
                0,
                u32,
                u32,
                Gcregoverlaystride_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregoverlaystride_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaystride {
            #[inline(always)]
            fn default() -> Gcregoverlaystride {
                <crate::RegValueT<Gcregoverlaystride_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdcoverlaytileincfg_SPEC;
        impl crate::sealed::RegSpec for Gcregdcoverlaytileincfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Tile Input Configuration Register.  Tile input configuration.  NOTE.. This register is double buffered."]
        pub type Gcregdcoverlaytileincfg = crate::RegValueT<Gcregdcoverlaytileincfg_SPEC>;

        impl Gcregdcoverlaytileincfg {
            #[doc = "Tile input data format 0 means non-tile input  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdcoverlaytileincfg_tile_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                gcregdcoverlaytileincfg::GcregdcoverlaytileincfgTileFormat,
                gcregdcoverlaytileincfg::GcregdcoverlaytileincfgTileFormat,
                Gcregdcoverlaytileincfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    gcregdcoverlaytileincfg::GcregdcoverlaytileincfgTileFormat,
                    gcregdcoverlaytileincfg::GcregdcoverlaytileincfgTileFormat,
                    Gcregdcoverlaytileincfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "YUV standard select. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdcoverlaytileincfg_yuv_standard(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x1,
                1,
                0,
                gcregdcoverlaytileincfg::GcregdcoverlaytileincfgYuvStandard,
                gcregdcoverlaytileincfg::GcregdcoverlaytileincfgYuvStandard,
                Gcregdcoverlaytileincfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x1,
                    1,
                    0,
                    gcregdcoverlaytileincfg::GcregdcoverlaytileincfgYuvStandard,
                    gcregdcoverlaytileincfg::GcregdcoverlaytileincfgYuvStandard,
                    Gcregdcoverlaytileincfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdcoverlaytileincfg {
            #[inline(always)]
            fn default() -> Gcregdcoverlaytileincfg {
                <crate::RegValueT<Gcregdcoverlaytileincfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregdcoverlaytileincfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdcoverlaytileincfgTileFormat_SPEC;
            pub type GcregdcoverlaytileincfgTileFormat =
                crate::EnumBitfieldStruct<u8, GcregdcoverlaytileincfgTileFormat_SPEC>;
            impl GcregdcoverlaytileincfgTileFormat {
                #[doc = "(none)"]
                pub const NONE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ARGB_8888: Self = Self::new(1);

                #[doc = "(none)"]
                pub const YUY_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const NV_12: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdcoverlaytileincfgYuvStandard_SPEC;
            pub type GcregdcoverlaytileincfgYuvStandard =
                crate::EnumBitfieldStruct<u8, GcregdcoverlaytileincfgYuvStandard_SPEC>;
            impl GcregdcoverlaytileincfgYuvStandard {
                #[doc = "(none)"]
                pub const BT_601: Self = Self::new(0);

                #[doc = "(none)"]
                pub const BT_709: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdctileuvoverlayadr_SPEC;
        impl crate::sealed::RegSpec for Gcregdctileuvoverlayadr_SPEC {
            type DataType = u32;
        }

        #[doc = "Starting address of the overlay UV. NOTE.. This register is double buffered."]
        pub type Gcregdctileuvoverlayadr = crate::RegValueT<Gcregdctileuvoverlayadr_SPEC>;

        impl Gcregdctileuvoverlayadr {
            #[doc = "32 bit address."]
            #[inline(always)]
            pub fn gcregdctileuvoverlayadr_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdctileuvoverlayadr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdctileuvoverlayadr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdctileuvoverlayadr {
            #[inline(always)]
            fn default() -> Gcregdctileuvoverlayadr {
                <crate::RegValueT<Gcregdctileuvoverlayadr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdctileuvoverlaystr_SPEC;
        impl crate::sealed::RegSpec for Gcregdctileuvoverlaystr_SPEC {
            type DataType = u32;
        }

        #[doc = "Stride of the overlay UV in bytes. NOTE.. This register is double buffered."]
        pub type Gcregdctileuvoverlaystr = crate::RegValueT<Gcregdctileuvoverlaystr_SPEC>;

        impl Gcregdctileuvoverlaystr {
            #[doc = "Number of bytes from start of one line to next line. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdctileuvoverlaystr_stride(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Gcregdctileuvoverlaystr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdctileuvoverlaystr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdctileuvoverlaystr {
            #[inline(always)]
            fn default() -> Gcregdctileuvoverlaystr {
                <crate::RegValueT<Gcregdctileuvoverlaystr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaytl_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaytl_SPEC {
            type DataType = u32;
        }

        #[doc = "Top left coordinate of panel pixel where the overlay should start.  Be aware there is no panning inside the overlay. NOTE.. This register is double buffered."]
        pub type Gcregoverlaytl = crate::RegValueT<Gcregoverlaytl_SPEC>;

        impl Gcregoverlaytl {
            #[doc = "Left boundary of overlay window."]
            #[inline(always)]
            pub fn gcregoverlaytl_x(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaytl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaytl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Top boundary of overlay window."]
            #[inline(always)]
            pub fn gcregoverlaytl_y(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaytl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaytl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaytl {
            #[inline(always)]
            fn default() -> Gcregoverlaytl {
                <crate::RegValueT<Gcregoverlaytl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaysize_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaysize_SPEC {
            type DataType = u32;
        }

        #[doc = "overlay size information. NOTE.. This register is double buffered."]
        pub type Gcregoverlaysize = crate::RegValueT<Gcregoverlaysize_SPEC>;

        impl Gcregoverlaysize {
            #[doc = "overlay width."]
            #[inline(always)]
            pub fn gcregoverlaysize_width(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaysize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaysize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "overlay height."]
            #[inline(always)]
            pub fn gcregoverlaysize_height(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaysize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaysize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaysize {
            #[inline(always)]
            fn default() -> Gcregoverlaysize {
                <crate::RegValueT<Gcregoverlaysize_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaycolorkey_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaycolorkey_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Color Key Start Address Register.  Start of color key range for overlay.  NOTE.. This register is double buffered."]
        pub type Gcregoverlaycolorkey = crate::RegValueT<Gcregoverlaycolorkey_SPEC>;

        impl Gcregoverlaycolorkey {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaycolorkey {
            #[inline(always)]
            fn default() -> Gcregoverlaycolorkey {
                <crate::RegValueT<Gcregoverlaycolorkey_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaycolorkeyhigh_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaycolorkeyhigh_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Color Key End Address Register.  End of color key range for overlay.  NOTE.. This register is double buffered."]
        pub type Gcregoverlaycolorkeyhigh = crate::RegValueT<Gcregoverlaycolorkeyhigh_SPEC>;

        impl Gcregoverlaycolorkeyhigh {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaycolorkeyhigh {
            #[inline(always)]
            fn default() -> Gcregoverlaycolorkeyhigh {
                <crate::RegValueT<Gcregoverlaycolorkeyhigh_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayalphablendconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayalphablendconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "Alpha Blending Configuration Register.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayalphablendconfig = crate::RegValueT<Gcregoverlayalphablendconfig_SPEC>;

        impl Gcregoverlayalphablendconfig {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_alpha_blend(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigAlphaBlend,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigAlphaBlend,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigAlphaBlend,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigAlphaBlend,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_src_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaMode,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaMode,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaMode,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaMode,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_src_global_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcGlobalAlphaMode,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcGlobalAlphaMode,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcGlobalAlphaMode,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcGlobalAlphaMode,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_src_blending_mode(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcBlendingMode,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcBlendingMode,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcBlendingMode,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcBlendingMode,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Src Blending factor is calculated from Src alpha."]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_src_alpha_factor(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaFactor,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaFactor,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaFactor,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigSrcAlphaFactor,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_dst_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaMode,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaMode,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    9,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaMode,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaMode,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_dst_global_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstGlobalAlphaMode,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstGlobalAlphaMode,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstGlobalAlphaMode,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstGlobalAlphaMode,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_dst_blending_mode(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstBlendingMode,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstBlendingMode,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    13,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstBlendingMode,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstBlendingMode,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Destination blending factor is calculated from Dst alpha."]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig_dst_alpha_factor(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaFactor,
                gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaFactor,
                Gcregoverlayalphablendconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaFactor,
                    gcregoverlayalphablendconfig::GcregoverlayalphablendconfigDstAlphaFactor,
                    Gcregoverlayalphablendconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayalphablendconfig {
            #[inline(always)]
            fn default() -> Gcregoverlayalphablendconfig {
                <crate::RegValueT<Gcregoverlayalphablendconfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregoverlayalphablendconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigAlphaBlend_SPEC;
            pub type GcregoverlayalphablendconfigAlphaBlend =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigAlphaBlend_SPEC>;
            impl GcregoverlayalphablendconfigAlphaBlend {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigSrcAlphaMode_SPEC;
            pub type GcregoverlayalphablendconfigSrcAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigSrcAlphaMode_SPEC>;
            impl GcregoverlayalphablendconfigSrcAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigSrcGlobalAlphaMode_SPEC;
            pub type GcregoverlayalphablendconfigSrcGlobalAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigSrcGlobalAlphaMode_SPEC>;
            impl GcregoverlayalphablendconfigSrcGlobalAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const GLOBAL: Self = Self::new(1);

                #[doc = "(none)"]
                pub const SCALED: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigSrcBlendingMode_SPEC;
            pub type GcregoverlayalphablendconfigSrcBlendingMode =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigSrcBlendingMode_SPEC>;
            impl GcregoverlayalphablendconfigSrcBlendingMode {
                #[doc = "(none)"]
                pub const ZERO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ONE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigSrcAlphaFactor_SPEC;
            pub type GcregoverlayalphablendconfigSrcAlphaFactor =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigSrcAlphaFactor_SPEC>;
            impl GcregoverlayalphablendconfigSrcAlphaFactor {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigDstAlphaMode_SPEC;
            pub type GcregoverlayalphablendconfigDstAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigDstAlphaMode_SPEC>;
            impl GcregoverlayalphablendconfigDstAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigDstGlobalAlphaMode_SPEC;
            pub type GcregoverlayalphablendconfigDstGlobalAlphaMode =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigDstGlobalAlphaMode_SPEC>;
            impl GcregoverlayalphablendconfigDstGlobalAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const GLOBAL: Self = Self::new(1);

                #[doc = "(none)"]
                pub const SCALED: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigDstBlendingMode_SPEC;
            pub type GcregoverlayalphablendconfigDstBlendingMode =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigDstBlendingMode_SPEC>;
            impl GcregoverlayalphablendconfigDstBlendingMode {
                #[doc = "(none)"]
                pub const ZERO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ONE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregoverlayalphablendconfigDstAlphaFactor_SPEC;
            pub type GcregoverlayalphablendconfigDstAlphaFactor =
                crate::EnumBitfieldStruct<u8, GcregoverlayalphablendconfigDstAlphaFactor_SPEC>;
            impl GcregoverlayalphablendconfigDstAlphaFactor {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayglobalalpha_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayglobalalpha_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay global alpha value.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayglobalalpha = crate::RegValueT<Gcregoverlayglobalalpha_SPEC>;

        impl Gcregoverlayglobalalpha {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayglobalalpha_src_alpha(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayglobalalpha_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayglobalalpha_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayglobalalpha_dst_alpha(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayglobalalpha_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayglobalalpha_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayglobalalpha {
            #[inline(always)]
            fn default() -> Gcregoverlayglobalalpha {
                <crate::RegValueT<Gcregoverlayglobalalpha_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayclearvalue_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayclearvalue_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Clear Value Register.  Clear value used when dcregOverlayConfig.Clear  is enabled, Format is A8R8G8B8.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayclearvalue = crate::RegValueT<Gcregoverlayclearvalue_SPEC>;

        impl Gcregoverlayclearvalue {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayclearvalue {
            #[inline(always)]
            fn default() -> Gcregoverlayclearvalue {
                <crate::RegValueT<Gcregoverlayclearvalue_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayconfig1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayconfig1_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Configuration Register.  Overlay control.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayconfig1 = crate::RegValueT<Gcregoverlayconfig1_SPEC>;

        impl Gcregoverlayconfig1 {
            #[doc = "The format of the overlay.  None means there is no  overlay. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig1_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                gcregoverlayconfig1::Gcregoverlayconfig1Format,
                gcregoverlayconfig1::Gcregoverlayconfig1Format,
                Gcregoverlayconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    gcregoverlayconfig1::Gcregoverlayconfig1Format,
                    gcregoverlayconfig1::Gcregoverlayconfig1Format,
                    Gcregoverlayconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable this overlay layer.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig1_enable(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1,
                1,
                0,
                gcregoverlayconfig1::Gcregoverlayconfig1Enable,
                gcregoverlayconfig1::Gcregoverlayconfig1Enable,
                Gcregoverlayconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1,
                    1,
                    0,
                    gcregoverlayconfig1::Gcregoverlayconfig1Enable,
                    gcregoverlayconfig1::Gcregoverlayconfig1Enable,
                    Gcregoverlayconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable clear. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig1_clear_en(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                gcregoverlayconfig1::Gcregoverlayconfig1ClearEn,
                gcregoverlayconfig1::Gcregoverlayconfig1ClearEn,
                Gcregoverlayconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    gcregoverlayconfig1::Gcregoverlayconfig1ClearEn,
                    gcregoverlayconfig1::Gcregoverlayconfig1ClearEn,
                    Gcregoverlayconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig1_swizzle(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x3,
                1,
                0,
                gcregoverlayconfig1::Gcregoverlayconfig1Swizzle,
                gcregoverlayconfig1::Gcregoverlayconfig1Swizzle,
                Gcregoverlayconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    17,
                    0x3,
                    1,
                    0,
                    gcregoverlayconfig1::Gcregoverlayconfig1Swizzle,
                    gcregoverlayconfig1::Gcregoverlayconfig1Swizzle,
                    Gcregoverlayconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable color key. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregoverlayconfig1_color_key_en(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x1,
                1,
                0,
                gcregoverlayconfig1::Gcregoverlayconfig1ColorKeyEn,
                gcregoverlayconfig1::Gcregoverlayconfig1ColorKeyEn,
                Gcregoverlayconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x1,
                    1,
                    0,
                    gcregoverlayconfig1::Gcregoverlayconfig1ColorKeyEn,
                    gcregoverlayconfig1::Gcregoverlayconfig1ColorKeyEn,
                    Gcregoverlayconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayconfig1 {
            #[inline(always)]
            fn default() -> Gcregoverlayconfig1 {
                <crate::RegValueT<Gcregoverlayconfig1_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregoverlayconfig1 {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayconfig1Format_SPEC;
            pub type Gcregoverlayconfig1Format =
                crate::EnumBitfieldStruct<u8, Gcregoverlayconfig1Format_SPEC>;
            impl Gcregoverlayconfig1Format {
                #[doc = "(none)"]
                pub const NONE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const A_4_R_4_G_4_B_4: Self = Self::new(1);

                #[doc = "(none)"]
                pub const A_1_R_5_G_5_B_5: Self = Self::new(2);

                #[doc = "(none)"]
                pub const R_5_G_6_B_5: Self = Self::new(3);

                #[doc = "(none)"]
                pub const A_8_R_8_G_8_B_8: Self = Self::new(4);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayconfig1Enable_SPEC;
            pub type Gcregoverlayconfig1Enable =
                crate::EnumBitfieldStruct<u8, Gcregoverlayconfig1Enable_SPEC>;
            impl Gcregoverlayconfig1Enable {
                #[doc = "(none)"]
                pub const DISABLE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLE: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayconfig1ClearEn_SPEC;
            pub type Gcregoverlayconfig1ClearEn =
                crate::EnumBitfieldStruct<u8, Gcregoverlayconfig1ClearEn_SPEC>;
            impl Gcregoverlayconfig1ClearEn {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayconfig1Swizzle_SPEC;
            pub type Gcregoverlayconfig1Swizzle =
                crate::EnumBitfieldStruct<u8, Gcregoverlayconfig1Swizzle_SPEC>;
            impl Gcregoverlayconfig1Swizzle {
                #[doc = "(none)"]
                pub const ARGB: Self = Self::new(0);

                #[doc = "(none)"]
                pub const RGBA: Self = Self::new(1);

                #[doc = "(none)"]
                pub const ABGR: Self = Self::new(2);

                #[doc = "(none)"]
                pub const BGRA: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayconfig1ColorKeyEn_SPEC;
            pub type Gcregoverlayconfig1ColorKeyEn =
                crate::EnumBitfieldStruct<u8, Gcregoverlayconfig1ColorKeyEn_SPEC>;
            impl Gcregoverlayconfig1ColorKeyEn {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayaddress1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayaddress1_SPEC {
            type DataType = u32;
        }

        #[doc = "Starting address of the overlay. NOTE.. This register is double buffered."]
        pub type Gcregoverlayaddress1 = crate::RegValueT<Gcregoverlayaddress1_SPEC>;

        impl Gcregoverlayaddress1 {
            #[doc = "32 bit address."]
            #[inline(always)]
            pub fn gcregoverlayaddress1_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregoverlayaddress1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregoverlayaddress1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayaddress1 {
            #[inline(always)]
            fn default() -> Gcregoverlayaddress1 {
                <crate::RegValueT<Gcregoverlayaddress1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaystride1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaystride1_SPEC {
            type DataType = u32;
        }

        #[doc = "Stride of the overlay in bytes. NOTE.. This register is double buffered."]
        pub type Gcregoverlaystride1 = crate::RegValueT<Gcregoverlaystride1_SPEC>;

        impl Gcregoverlaystride1 {
            #[doc = "Number of bytes from start of one line to next line."]
            #[inline(always)]
            pub fn gcregoverlaystride1_stride(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1ffff,
                1,
                0,
                u32,
                u32,
                Gcregoverlaystride1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregoverlaystride1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaystride1 {
            #[inline(always)]
            fn default() -> Gcregoverlaystride1 {
                <crate::RegValueT<Gcregoverlaystride1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaytl1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaytl1_SPEC {
            type DataType = u32;
        }

        #[doc = "Top left coordinate of panel pixel where the overlay should start.  Be aware there is no panning inside the overlay. NOTE.. This register is double buffered."]
        pub type Gcregoverlaytl1 = crate::RegValueT<Gcregoverlaytl1_SPEC>;

        impl Gcregoverlaytl1 {
            #[doc = "Left boundary of overlay window."]
            #[inline(always)]
            pub fn gcregoverlaytl1_x(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaytl1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaytl1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Top boundary of overlay window."]
            #[inline(always)]
            pub fn gcregoverlaytl1_y(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaytl1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaytl1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaytl1 {
            #[inline(always)]
            fn default() -> Gcregoverlaytl1 {
                <crate::RegValueT<Gcregoverlaytl1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaysize1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaysize1_SPEC {
            type DataType = u32;
        }

        #[doc = "overlay1 size information. NOTE.. This register is double buffered."]
        pub type Gcregoverlaysize1 = crate::RegValueT<Gcregoverlaysize1_SPEC>;

        impl Gcregoverlaysize1 {
            #[doc = "overlay1 width."]
            #[inline(always)]
            pub fn gcregoverlaysize1_width(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaysize1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaysize1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "overlay1 height."]
            #[inline(always)]
            pub fn gcregoverlaysize1_height(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregoverlaysize1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregoverlaysize1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaysize1 {
            #[inline(always)]
            fn default() -> Gcregoverlaysize1 {
                <crate::RegValueT<Gcregoverlaysize1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaycolorkey1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaycolorkey1_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Color Key Start Address Register.  Start of color key range for overlay.  NOTE.. This register is double buffered."]
        pub type Gcregoverlaycolorkey1 = crate::RegValueT<Gcregoverlaycolorkey1_SPEC>;

        impl Gcregoverlaycolorkey1 {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey1_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey1_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey1_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregoverlaycolorkey1_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkey1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkey1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaycolorkey1 {
            #[inline(always)]
            fn default() -> Gcregoverlaycolorkey1 {
                <crate::RegValueT<Gcregoverlaycolorkey1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlaycolorkeyhigh1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlaycolorkeyhigh1_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Color Key End Address Register.  End of color key range for overlay.  NOTE.. This register is double buffered."]
        pub type Gcregoverlaycolorkeyhigh1 = crate::RegValueT<Gcregoverlaycolorkeyhigh1_SPEC>;

        impl Gcregoverlaycolorkeyhigh1 {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh1_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh1_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh1_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregoverlaycolorkeyhigh1_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlaycolorkeyhigh1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlaycolorkeyhigh1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlaycolorkeyhigh1 {
            #[inline(always)]
            fn default() -> Gcregoverlaycolorkeyhigh1 {
                <crate::RegValueT<Gcregoverlaycolorkeyhigh1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayalphablendconfig1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayalphablendconfig1_SPEC {
            type DataType = u32;
        }

        #[doc = "Alpha Blending Configuration Register.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayalphablendconfig1 =
            crate::RegValueT<Gcregoverlayalphablendconfig1_SPEC>;

        impl Gcregoverlayalphablendconfig1 {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_alpha_blend(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1AlphaBlend,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1AlphaBlend,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1AlphaBlend,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1AlphaBlend,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_src_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaMode,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaMode,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaMode,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaMode,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_src_global_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcGlobalAlphaMode,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcGlobalAlphaMode,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcGlobalAlphaMode,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcGlobalAlphaMode,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_src_blending_mode(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcBlendingMode,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcBlendingMode,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcBlendingMode,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcBlendingMode,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Src Blending factor is calculated from Src alpha."]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_src_alpha_factor(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaFactor,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaFactor,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaFactor,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1SrcAlphaFactor,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_dst_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaMode,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaMode,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    9,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaMode,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaMode,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_dst_global_alpha_mode(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstGlobalAlphaMode,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstGlobalAlphaMode,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstGlobalAlphaMode,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstGlobalAlphaMode,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_dst_blending_mode(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x3,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstBlendingMode,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstBlendingMode,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    13,
                    0x3,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstBlendingMode,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstBlendingMode,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Destination blending factor is calculated from Dst alpha."]
            #[inline(always)]
            pub fn gcregoverlayalphablendconfig1_dst_alpha_factor(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1,
                1,
                0,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaFactor,
                gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaFactor,
                Gcregoverlayalphablendconfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1,
                    1,
                    0,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaFactor,
                    gcregoverlayalphablendconfig1::Gcregoverlayalphablendconfig1DstAlphaFactor,
                    Gcregoverlayalphablendconfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayalphablendconfig1 {
            #[inline(always)]
            fn default() -> Gcregoverlayalphablendconfig1 {
                <crate::RegValueT<Gcregoverlayalphablendconfig1_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregoverlayalphablendconfig1 {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1AlphaBlend_SPEC;
            pub type Gcregoverlayalphablendconfig1AlphaBlend =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1AlphaBlend_SPEC>;
            impl Gcregoverlayalphablendconfig1AlphaBlend {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1SrcAlphaMode_SPEC;
            pub type Gcregoverlayalphablendconfig1SrcAlphaMode =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1SrcAlphaMode_SPEC>;
            impl Gcregoverlayalphablendconfig1SrcAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1SrcGlobalAlphaMode_SPEC;
            pub type Gcregoverlayalphablendconfig1SrcGlobalAlphaMode =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1SrcGlobalAlphaMode_SPEC>;
            impl Gcregoverlayalphablendconfig1SrcGlobalAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const GLOBAL: Self = Self::new(1);

                #[doc = "(none)"]
                pub const SCALED: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1SrcBlendingMode_SPEC;
            pub type Gcregoverlayalphablendconfig1SrcBlendingMode =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1SrcBlendingMode_SPEC>;
            impl Gcregoverlayalphablendconfig1SrcBlendingMode {
                #[doc = "(none)"]
                pub const ZERO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ONE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1SrcAlphaFactor_SPEC;
            pub type Gcregoverlayalphablendconfig1SrcAlphaFactor =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1SrcAlphaFactor_SPEC>;
            impl Gcregoverlayalphablendconfig1SrcAlphaFactor {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1DstAlphaMode_SPEC;
            pub type Gcregoverlayalphablendconfig1DstAlphaMode =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1DstAlphaMode_SPEC>;
            impl Gcregoverlayalphablendconfig1DstAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1DstGlobalAlphaMode_SPEC;
            pub type Gcregoverlayalphablendconfig1DstGlobalAlphaMode =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1DstGlobalAlphaMode_SPEC>;
            impl Gcregoverlayalphablendconfig1DstGlobalAlphaMode {
                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(0);

                #[doc = "(none)"]
                pub const GLOBAL: Self = Self::new(1);

                #[doc = "(none)"]
                pub const SCALED: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1DstBlendingMode_SPEC;
            pub type Gcregoverlayalphablendconfig1DstBlendingMode =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1DstBlendingMode_SPEC>;
            impl Gcregoverlayalphablendconfig1DstBlendingMode {
                #[doc = "(none)"]
                pub const ZERO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ONE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const NORMAL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const INVERSED: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Gcregoverlayalphablendconfig1DstAlphaFactor_SPEC;
            pub type Gcregoverlayalphablendconfig1DstAlphaFactor =
                crate::EnumBitfieldStruct<u8, Gcregoverlayalphablendconfig1DstAlphaFactor_SPEC>;
            impl Gcregoverlayalphablendconfig1DstAlphaFactor {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayglobalalpha1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayglobalalpha1_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay global alpha value.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayglobalalpha1 = crate::RegValueT<Gcregoverlayglobalalpha1_SPEC>;

        impl Gcregoverlayglobalalpha1 {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayglobalalpha1_src_alpha(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayglobalalpha1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayglobalalpha1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregoverlayglobalalpha1_dst_alpha(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayglobalalpha1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayglobalalpha1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayglobalalpha1 {
            #[inline(always)]
            fn default() -> Gcregoverlayglobalalpha1 {
                <crate::RegValueT<Gcregoverlayglobalalpha1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregoverlayclearvalue1_SPEC;
        impl crate::sealed::RegSpec for Gcregoverlayclearvalue1_SPEC {
            type DataType = u32;
        }

        #[doc = "Overlay Clear Value Register.  Clear value used when dcregOverlayConfig.Clear  is enabled, Format is A8R8G8B8.  NOTE.. This register is double buffered."]
        pub type Gcregoverlayclearvalue1 = crate::RegValueT<Gcregoverlayclearvalue1_SPEC>;

        impl Gcregoverlayclearvalue1 {
            #[doc = "8 bit blue color."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue1_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit green color."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue1_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit red color."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue1_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "8 bit alpha value."]
            #[inline(always)]
            pub fn gcregoverlayclearvalue1_alpha(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregoverlayclearvalue1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregoverlayclearvalue1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregoverlayclearvalue1 {
            #[inline(always)]
            fn default() -> Gcregoverlayclearvalue1 {
                <crate::RegValueT<Gcregoverlayclearvalue1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdisplaydithertablelow_SPEC;
        impl crate::sealed::RegSpec for Gcregdisplaydithertablelow_SPEC {
            type DataType = u32;
        }

        #[doc = "Dither Threshold Table Register."]
        pub type Gcregdisplaydithertablelow = crate::RegValueT<Gcregdisplaydithertablelow_SPEC>;

        impl Gcregdisplaydithertablelow {
            #[doc = "Dither threshold value for x,y=0,0."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y0_x0(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=1,0."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y0_x1(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=2,0."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y0_x2(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=3,0."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y0_x3(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=0,1."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y1_x0(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=1,1."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y1_x1(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=2,1."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y1_x2(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=3,1."]
            #[inline(always)]
            pub fn gcregdisplaydithertablelow_y1_x3(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablelow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablelow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdisplaydithertablelow {
            #[inline(always)]
            fn default() -> Gcregdisplaydithertablelow {
                <crate::RegValueT<Gcregdisplaydithertablelow_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdisplaydithertablehigh_SPEC;
        impl crate::sealed::RegSpec for Gcregdisplaydithertablehigh_SPEC {
            type DataType = u32;
        }

        #[doc = "Dither Threshold Table Register."]
        pub type Gcregdisplaydithertablehigh = crate::RegValueT<Gcregdisplaydithertablehigh_SPEC>;

        impl Gcregdisplaydithertablehigh {
            #[doc = "Dither threshold value for x,y=0,2."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y2_x0(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=1,2."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y2_x1(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=2,2."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y2_x2(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=3,2."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y2_x3(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=0,3."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y3_x0(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=1,3."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y3_x1(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=2,3."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y3_x2(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Dither threshold value for x,y=3,3."]
            #[inline(always)]
            pub fn gcregdisplaydithertablehigh_y3_x3(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdisplaydithertablehigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdisplaydithertablehigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdisplaydithertablehigh {
            #[inline(always)]
            fn default() -> Gcregdisplaydithertablehigh {
                <crate::RegValueT<Gcregdisplaydithertablehigh_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregpanelconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregpanelconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "Panel Configuration Register."]
        pub type Gcregpanelconfig = crate::RegValueT<Gcregpanelconfig_SPEC>;

        impl Gcregpanelconfig {
            #[doc = "Data Enable enabled/disabled."]
            #[inline(always)]
            pub fn gcregpanelconfig_de(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregpanelconfig::GcregpanelconfigDe,
                gcregpanelconfig::GcregpanelconfigDe,
                Gcregpanelconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregpanelconfig::GcregpanelconfigDe,
                    gcregpanelconfig::GcregpanelconfigDe,
                    Gcregpanelconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Data Enable polarity."]
            #[inline(always)]
            pub fn gcregpanelconfig_de_polarity(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregpanelconfig::GcregpanelconfigDePolarity,
                gcregpanelconfig::GcregpanelconfigDePolarity,
                Gcregpanelconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregpanelconfig::GcregpanelconfigDePolarity,
                    gcregpanelconfig::GcregpanelconfigDePolarity,
                    Gcregpanelconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Data polarity."]
            #[inline(always)]
            pub fn gcregpanelconfig_data_polarity(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                gcregpanelconfig::GcregpanelconfigDataPolarity,
                gcregpanelconfig::GcregpanelconfigDataPolarity,
                Gcregpanelconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    gcregpanelconfig::GcregpanelconfigDataPolarity,
                    gcregpanelconfig::GcregpanelconfigDataPolarity,
                    Gcregpanelconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Clock enable/disable."]
            #[inline(always)]
            pub fn gcregpanelconfig_clock(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                gcregpanelconfig::GcregpanelconfigClock,
                gcregpanelconfig::GcregpanelconfigClock,
                Gcregpanelconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    gcregpanelconfig::GcregpanelconfigClock,
                    gcregpanelconfig::GcregpanelconfigClock,
                    Gcregpanelconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Clock polarity."]
            #[inline(always)]
            pub fn gcregpanelconfig_clock_polarity(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x1,
                1,
                0,
                gcregpanelconfig::GcregpanelconfigClockPolarity,
                gcregpanelconfig::GcregpanelconfigClockPolarity,
                Gcregpanelconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    9,
                    0x1,
                    1,
                    0,
                    gcregpanelconfig::GcregpanelconfigClockPolarity,
                    gcregpanelconfig::GcregpanelconfigClockPolarity,
                    Gcregpanelconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregpanelconfig {
            #[inline(always)]
            fn default() -> Gcregpanelconfig {
                <crate::RegValueT<Gcregpanelconfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregpanelconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelconfigDe_SPEC;
            pub type GcregpanelconfigDe = crate::EnumBitfieldStruct<u8, GcregpanelconfigDe_SPEC>;
            impl GcregpanelconfigDe {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelconfigDePolarity_SPEC;
            pub type GcregpanelconfigDePolarity =
                crate::EnumBitfieldStruct<u8, GcregpanelconfigDePolarity_SPEC>;
            impl GcregpanelconfigDePolarity {
                #[doc = "(none)"]
                pub const POSITIVE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const NEGATIVE: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelconfigDataPolarity_SPEC;
            pub type GcregpanelconfigDataPolarity =
                crate::EnumBitfieldStruct<u8, GcregpanelconfigDataPolarity_SPEC>;
            impl GcregpanelconfigDataPolarity {
                #[doc = "(none)"]
                pub const POSITIVE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const NEGATIVE: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelconfigClock_SPEC;
            pub type GcregpanelconfigClock =
                crate::EnumBitfieldStruct<u8, GcregpanelconfigClock_SPEC>;
            impl GcregpanelconfigClock {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelconfigClockPolarity_SPEC;
            pub type GcregpanelconfigClockPolarity =
                crate::EnumBitfieldStruct<u8, GcregpanelconfigClockPolarity_SPEC>;
            impl GcregpanelconfigClockPolarity {
                #[doc = "(none)"]
                pub const POSITIVE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const NEGATIVE: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregpanelcontrol_SPEC;
        impl crate::sealed::RegSpec for Gcregpanelcontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Panel control Register."]
        pub type Gcregpanelcontrol = crate::RegValueT<Gcregpanelcontrol_SPEC>;

        impl Gcregpanelcontrol {
            #[doc = "The valid field defines whether we can copy a new set of registers at the next VBLANK or not.  This ensures a frame will always start with a valid working set if this register is programmed last, which reduces the need for SW to wait for the start of a VBLANK signal in order to ensure all states are loaded before the next VBLANK."]
            #[inline(always)]
            pub fn gcregpanelcontrol_valid(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregpanelcontrol::GcregpanelcontrolValid,
                gcregpanelcontrol::GcregpanelcontrolValid,
                Gcregpanelcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregpanelcontrol::GcregpanelcontrolValid,
                    gcregpanelcontrol::GcregpanelcontrolValid,
                    Gcregpanelcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Interface of DPI"]
            #[inline(always)]
            pub fn gcregpanelcontrol_back_pressure_disable(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregpanelcontrol::GcregpanelcontrolBackPressureDisable,
                gcregpanelcontrol::GcregpanelcontrolBackPressureDisable,
                Gcregpanelcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregpanelcontrol::GcregpanelcontrolBackPressureDisable,
                    gcregpanelcontrol::GcregpanelcontrolBackPressureDisable,
                    Gcregpanelcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregpanelcontrol {
            #[inline(always)]
            fn default() -> Gcregpanelcontrol {
                <crate::RegValueT<Gcregpanelcontrol_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregpanelcontrol {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelcontrolValid_SPEC;
            pub type GcregpanelcontrolValid =
                crate::EnumBitfieldStruct<u8, GcregpanelcontrolValid_SPEC>;
            impl GcregpanelcontrolValid {
                #[doc = "(none)"]
                pub const PENDING: Self = Self::new(0);

                #[doc = "(none)"]
                pub const WORKING: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelcontrolBackPressureDisable_SPEC;
            pub type GcregpanelcontrolBackPressureDisable =
                crate::EnumBitfieldStruct<u8, GcregpanelcontrolBackPressureDisable_SPEC>;
            impl GcregpanelcontrolBackPressureDisable {
                #[doc = "(none)"]
                pub const NO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const YES: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregpanelfunction_SPEC;
        impl crate::sealed::RegSpec for Gcregpanelfunction_SPEC {
            type DataType = u32;
        }

        #[doc = "Panel function Register. NOTE.. This register is double buffered."]
        pub type Gcregpanelfunction = crate::RegValueT<Gcregpanelfunction_SPEC>;

        impl Gcregpanelfunction {
            #[doc = "When Output is enabled, pixels will be displayed.  When Output is disabled, all pixels will be black.  This allows a panel to have correct timing but without any pixels. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregpanelfunction_output(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregpanelfunction::GcregpanelfunctionOutput,
                gcregpanelfunction::GcregpanelfunctionOutput,
                Gcregpanelfunction_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregpanelfunction::GcregpanelfunctionOutput,
                    gcregpanelfunction::GcregpanelfunctionOutput,
                    Gcregpanelfunction_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "When Gamma is enabled, the R, G, and B channels will be routed through the Gamma LUT to perform gamma correction. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregpanelfunction_gamma(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregpanelfunction::GcregpanelfunctionGamma,
                gcregpanelfunction::GcregpanelfunctionGamma,
                Gcregpanelfunction_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregpanelfunction::GcregpanelfunctionGamma,
                    gcregpanelfunction::GcregpanelfunctionGamma,
                    Gcregpanelfunction_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enabling dithering allows R8G8B8 modes to show better on  panels with less bits-per-pixel. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregpanelfunction_dither(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x1,
                1,
                0,
                gcregpanelfunction::GcregpanelfunctionDither,
                gcregpanelfunction::GcregpanelfunctionDither,
                Gcregpanelfunction_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x1,
                    1,
                    0,
                    gcregpanelfunction::GcregpanelfunctionDither,
                    gcregpanelfunction::GcregpanelfunctionDither,
                    Gcregpanelfunction_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregpanelfunction {
            #[inline(always)]
            fn default() -> Gcregpanelfunction {
                <crate::RegValueT<Gcregpanelfunction_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregpanelfunction {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelfunctionOutput_SPEC;
            pub type GcregpanelfunctionOutput =
                crate::EnumBitfieldStruct<u8, GcregpanelfunctionOutput_SPEC>;
            impl GcregpanelfunctionOutput {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelfunctionGamma_SPEC;
            pub type GcregpanelfunctionGamma =
                crate::EnumBitfieldStruct<u8, GcregpanelfunctionGamma_SPEC>;
            impl GcregpanelfunctionGamma {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelfunctionDither_SPEC;
            pub type GcregpanelfunctionDither =
                crate::EnumBitfieldStruct<u8, GcregpanelfunctionDither_SPEC>;
            impl GcregpanelfunctionDither {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregpanelworking_SPEC;
        impl crate::sealed::RegSpec for Gcregpanelworking_SPEC {
            type DataType = u32;
        }

        #[doc = "Register to trigger Display Controller."]
        pub type Gcregpanelworking = crate::RegValueT<Gcregpanelworking_SPEC>;

        impl Gcregpanelworking {
            #[doc = "Writing a one in this register will force a reset of the display controller.  All registers will be copied to the working set and counters will be reset to the end of HSYNC and VSYNC."]
            #[inline(always)]
            pub fn gcregpanelworking_working(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregpanelworking::GcregpanelworkingWorking,
                gcregpanelworking::GcregpanelworkingWorking,
                Gcregpanelworking_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregpanelworking::GcregpanelworkingWorking,
                    gcregpanelworking::GcregpanelworkingWorking,
                    Gcregpanelworking_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregpanelworking {
            #[inline(always)]
            fn default() -> Gcregpanelworking {
                <crate::RegValueT<Gcregpanelworking_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregpanelworking {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelworkingWorking_SPEC;
            pub type GcregpanelworkingWorking =
                crate::EnumBitfieldStruct<u8, GcregpanelworkingWorking_SPEC>;
            impl GcregpanelworkingWorking {
                #[doc = "(none)"]
                pub const WORKING: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregpanelstate_SPEC;
        impl crate::sealed::RegSpec for Gcregpanelstate_SPEC {
            type DataType = u32;
        }

        #[doc = "Register representing the Display Controller status. READ ONLY."]
        pub type Gcregpanelstate = crate::RegValueT<Gcregpanelstate_SPEC>;

        impl Gcregpanelstate {
            #[doc = "When the display FIFO underflows, this bit gets set to one.  Reading this register will reset it back to zero."]
            #[inline(always)]
            pub fn gcregpanelstate_video_under_flow(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcregpanelstate::GcregpanelstateVideoUnderFlow,
                gcregpanelstate::GcregpanelstateVideoUnderFlow,
                Gcregpanelstate_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcregpanelstate::GcregpanelstateVideoUnderFlow,
                    gcregpanelstate::GcregpanelstateVideoUnderFlow,
                    Gcregpanelstate_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When the overlay FIFO underflows, this bit gets set to  one. Reading this register will reset it back to zero."]
            #[inline(always)]
            pub fn gcregpanelstate_overlay_under_flow(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x1,
                1,
                0,
                gcregpanelstate::GcregpanelstateOverlayUnderFlow,
                gcregpanelstate::GcregpanelstateOverlayUnderFlow,
                Gcregpanelstate_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x1,
                    1,
                    0,
                    gcregpanelstate::GcregpanelstateOverlayUnderFlow,
                    gcregpanelstate::GcregpanelstateOverlayUnderFlow,
                    Gcregpanelstate_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When the overlay FIFO underflows, this bit gets set to  one. Reading this register will reset it back to zero."]
            #[inline(always)]
            pub fn gcregpanelstate_overlay_under_flow1(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1,
                1,
                0,
                gcregpanelstate::GcregpanelstateOverlayUnderFlow1,
                gcregpanelstate::GcregpanelstateOverlayUnderFlow1,
                Gcregpanelstate_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1,
                    1,
                    0,
                    gcregpanelstate::GcregpanelstateOverlayUnderFlow1,
                    gcregpanelstate::GcregpanelstateOverlayUnderFlow1,
                    Gcregpanelstate_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregpanelstate {
            #[inline(always)]
            fn default() -> Gcregpanelstate {
                <crate::RegValueT<Gcregpanelstate_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregpanelstate {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelstateVideoUnderFlow_SPEC;
            pub type GcregpanelstateVideoUnderFlow =
                crate::EnumBitfieldStruct<u8, GcregpanelstateVideoUnderFlow_SPEC>;
            impl GcregpanelstateVideoUnderFlow {
                #[doc = "(none)"]
                pub const NO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const YES: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelstateOverlayUnderFlow_SPEC;
            pub type GcregpanelstateOverlayUnderFlow =
                crate::EnumBitfieldStruct<u8, GcregpanelstateOverlayUnderFlow_SPEC>;
            impl GcregpanelstateOverlayUnderFlow {
                #[doc = "(none)"]
                pub const NO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const YES: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregpanelstateOverlayUnderFlow1_SPEC;
            pub type GcregpanelstateOverlayUnderFlow1 =
                crate::EnumBitfieldStruct<u8, GcregpanelstateOverlayUnderFlow1_SPEC>;
            impl GcregpanelstateOverlayUnderFlow1 {
                #[doc = "(none)"]
                pub const NO: Self = Self::new(0);

                #[doc = "(none)"]
                pub const YES: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcreghdisplay_SPEC;
        impl crate::sealed::RegSpec for Gcreghdisplay_SPEC {
            type DataType = u32;
        }

        #[doc = "Horizontal Display Total and Visible Pixel Count Register.  Horizontal Total and Display End counters.  NOTE.. This register is double buffered."]
        pub type Gcreghdisplay = crate::RegValueT<Gcreghdisplay_SPEC>;

        impl Gcreghdisplay {
            #[doc = "Number of visible horizontal pixels. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcreghdisplay_display_end(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                Gcreghdisplay_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcreghdisplay_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Total number of horizontal pixels. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcreghdisplay_total(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1fff,
                1,
                0,
                u16,
                u16,
                Gcreghdisplay_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcreghdisplay_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcreghdisplay {
            #[inline(always)]
            fn default() -> Gcreghdisplay {
                <crate::RegValueT<Gcreghdisplay_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcreghsync_SPEC;
        impl crate::sealed::RegSpec for Gcreghsync_SPEC {
            type DataType = u32;
        }

        #[doc = "Horizontal Sync Counter Register.  Horizontal Sync counters.  NOTE.. This register is double buffered."]
        pub type Gcreghsync = crate::RegValueT<Gcreghsync_SPEC>;

        impl Gcreghsync {
            #[doc = "Start of horizontal sync pulse.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcreghsync_start(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                Gcreghsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcreghsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "End of horizontal sync pulse.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcreghsync_end(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1fff,
                1,
                0,
                u16,
                u16,
                Gcreghsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcreghsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Horizontal sync pulse control.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcreghsync_pulse(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x1,
                1,
                0,
                gcreghsync::GcreghsyncPulse,
                gcreghsync::GcreghsyncPulse,
                Gcreghsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x1,
                    1,
                    0,
                    gcreghsync::GcreghsyncPulse,
                    gcreghsync::GcreghsyncPulse,
                    Gcreghsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Polarity of the horizontal sync pulse.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcreghsync_polarity(
                self,
            ) -> crate::common::RegisterField<
                31,
                0x1,
                1,
                0,
                gcreghsync::GcreghsyncPolarity,
                gcreghsync::GcreghsyncPolarity,
                Gcreghsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    31,
                    0x1,
                    1,
                    0,
                    gcreghsync::GcreghsyncPolarity,
                    gcreghsync::GcreghsyncPolarity,
                    Gcreghsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcreghsync {
            #[inline(always)]
            fn default() -> Gcreghsync {
                <crate::RegValueT<Gcreghsync_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcreghsync {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcreghsyncPulse_SPEC;
            pub type GcreghsyncPulse = crate::EnumBitfieldStruct<u8, GcreghsyncPulse_SPEC>;
            impl GcreghsyncPulse {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcreghsyncPolarity_SPEC;
            pub type GcreghsyncPolarity = crate::EnumBitfieldStruct<u8, GcreghsyncPolarity_SPEC>;
            impl GcreghsyncPolarity {
                #[doc = "(none)"]
                pub const POSITIVE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const NEGATIVE: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregvdisplay_SPEC;
        impl crate::sealed::RegSpec for Gcregvdisplay_SPEC {
            type DataType = u32;
        }

        #[doc = "Vertical Total and Visible Pixel Count Register.  Vertical Total and Display End counters.  NOTE.. This register is double buffered."]
        pub type Gcregvdisplay = crate::RegValueT<Gcregvdisplay_SPEC>;

        impl Gcregvdisplay {
            #[doc = "Number of visible vertical lines.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvdisplay_display_end(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregvdisplay_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregvdisplay_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Total number of vertical lines.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvdisplay_total(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregvdisplay_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregvdisplay_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregvdisplay {
            #[inline(always)]
            fn default() -> Gcregvdisplay {
                <crate::RegValueT<Gcregvdisplay_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregvsync_SPEC;
        impl crate::sealed::RegSpec for Gcregvsync_SPEC {
            type DataType = u32;
        }

        #[doc = "Vertical Sync Counter Register.  Vertical Sync counters.  NOTE.. This register is double buffered."]
        pub type Gcregvsync = crate::RegValueT<Gcregvsync_SPEC>;

        impl Gcregvsync {
            #[doc = "Start of the vertical sync pulse. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvsync_start(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregvsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregvsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "End of the vertical sync pulse. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvsync_end(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregvsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregvsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Vertical sync pulse control. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvsync_pulse(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x1,
                1,
                0,
                gcregvsync::GcregvsyncPulse,
                gcregvsync::GcregvsyncPulse,
                Gcregvsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x1,
                    1,
                    0,
                    gcregvsync::GcregvsyncPulse,
                    gcregvsync::GcregvsyncPulse,
                    Gcregvsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Polarity of the vertical sync pulse. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregvsync_polarity(
                self,
            ) -> crate::common::RegisterField<
                31,
                0x1,
                1,
                0,
                gcregvsync::GcregvsyncPolarity,
                gcregvsync::GcregvsyncPolarity,
                Gcregvsync_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    31,
                    0x1,
                    1,
                    0,
                    gcregvsync::GcregvsyncPolarity,
                    gcregvsync::GcregvsyncPolarity,
                    Gcregvsync_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregvsync {
            #[inline(always)]
            fn default() -> Gcregvsync {
                <crate::RegValueT<Gcregvsync_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregvsync {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvsyncPulse_SPEC;
            pub type GcregvsyncPulse = crate::EnumBitfieldStruct<u8, GcregvsyncPulse_SPEC>;
            impl GcregvsyncPulse {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregvsyncPolarity_SPEC;
            pub type GcregvsyncPolarity = crate::EnumBitfieldStruct<u8, GcregvsyncPolarity_SPEC>;
            impl GcregvsyncPolarity {
                #[doc = "(none)"]
                pub const POSITIVE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const NEGATIVE: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdisplaycurrentlocation_SPEC;
        impl crate::sealed::RegSpec for Gcregdisplaycurrentlocation_SPEC {
            type DataType = u32;
        }

        #[doc = "Display Current Location Register.  Current x,y location of display controller. READ ONLY."]
        pub type Gcregdisplaycurrentlocation = crate::RegValueT<Gcregdisplaycurrentlocation_SPEC>;

        impl Gcregdisplaycurrentlocation {
            #[doc = "Current X location."]
            #[inline(always)]
            pub fn gcregdisplaycurrentlocation_x(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Gcregdisplaycurrentlocation_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdisplaycurrentlocation_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Current Y location."]
            #[inline(always)]
            pub fn gcregdisplaycurrentlocation_y(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Gcregdisplaycurrentlocation_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdisplaycurrentlocation_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdisplaycurrentlocation {
            #[inline(always)]
            fn default() -> Gcregdisplaycurrentlocation {
                <crate::RegValueT<Gcregdisplaycurrentlocation_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcreggammaindex_SPEC;
        impl crate::sealed::RegSpec for Gcreggammaindex_SPEC {
            type DataType = u32;
        }

        #[doc = "Gamma Index Register.  Index into gamma table.  See gcregGammaData for more  information."]
        pub type Gcreggammaindex = crate::RegValueT<Gcreggammaindex_SPEC>;

        impl Gcreggammaindex {
            #[doc = "Index into gamma table."]
            #[inline(always)]
            pub fn gcreggammaindex_index(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcreggammaindex_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcreggammaindex_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcreggammaindex {
            #[inline(always)]
            fn default() -> Gcreggammaindex {
                <crate::RegValueT<Gcreggammaindex_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcreggammadata_SPEC;
        impl crate::sealed::RegSpec for Gcreggammadata_SPEC {
            type DataType = u32;
        }

        #[doc = "Gamma Data Register.  Translation values for the gamma table.  When this register  gets written, the data gets stored in the gamma table at the  index specified by the gcregGammaIndex register.  After the  register is written, the index gets incremented."]
        pub type Gcreggammadata = crate::RegValueT<Gcreggammadata_SPEC>;

        impl Gcreggammadata {
            #[doc = "Blue translation value."]
            #[inline(always)]
            pub fn gcreggammadata_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcreggammadata_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcreggammadata_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }

            #[doc = "Green translation value."]
            #[inline(always)]
            pub fn gcreggammadata_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcreggammadata_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcreggammadata_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }

            #[doc = "Red translation value."]
            #[inline(always)]
            pub fn gcreggammadata_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcreggammadata_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcreggammadata_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcreggammadata {
            #[inline(always)]
            fn default() -> Gcreggammadata {
                <crate::RegValueT<Gcreggammadata_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregcursorconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregcursorconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "Cursor Configuration Register.  Configuration register for the cursor.  Double-buffered values in this register cannot be read  while a flip is in progress.  NOTE.. This register is double buffered."]
        pub type Gcregcursorconfig = crate::RegValueT<Gcregcursorconfig_SPEC>;

        impl Gcregcursorconfig {
            #[doc = "Format of the cursor.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorconfig_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                gcregcursorconfig::GcregcursorconfigFormat,
                gcregcursorconfig::GcregcursorconfigFormat,
                Gcregcursorconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    gcregcursorconfig::GcregcursorconfigFormat,
                    gcregcursorconfig::GcregcursorconfigFormat,
                    Gcregcursorconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Vertical offset to cursor hotspot.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorconfig_hot_spot_y(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1f,
                1,
                0,
                u8,
                u8,
                Gcregcursorconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Horizontal offset to cursor hotspot.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorconfig_hot_spot_x(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1f,
                1,
                0,
                u8,
                u8,
                Gcregcursorconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregcursorconfig {
            #[inline(always)]
            fn default() -> Gcregcursorconfig {
                <crate::RegValueT<Gcregcursorconfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregcursorconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregcursorconfigFormat_SPEC;
            pub type GcregcursorconfigFormat =
                crate::EnumBitfieldStruct<u8, GcregcursorconfigFormat_SPEC>;
            impl GcregcursorconfigFormat {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const MASKED: Self = Self::new(1);

                #[doc = "(none)"]
                pub const A_8_R_8_G_8_B_8: Self = Self::new(2);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregcursoraddress_SPEC;
        impl crate::sealed::RegSpec for Gcregcursoraddress_SPEC {
            type DataType = u32;
        }

        #[doc = "Cursor Base Address Register.  Address of the cursor shape.  NOTE.. This register is double buffered."]
        pub type Gcregcursoraddress = crate::RegValueT<Gcregcursoraddress_SPEC>;

        impl Gcregcursoraddress {
            #[doc = "32 bit address."]
            #[inline(always)]
            pub fn gcregcursoraddress_address(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregcursoraddress_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregcursoraddress_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregcursoraddress {
            #[inline(always)]
            fn default() -> Gcregcursoraddress {
                <crate::RegValueT<Gcregcursoraddress_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregcursorlocation_SPEC;
        impl crate::sealed::RegSpec for Gcregcursorlocation_SPEC {
            type DataType = u32;
        }

        #[doc = "Cursor Location Register.  Location of the cursor on the owning display.  NOTE.. This register is double buffered."]
        pub type Gcregcursorlocation = crate::RegValueT<Gcregcursorlocation_SPEC>;

        impl Gcregcursorlocation {
            #[doc = "X location of cursor\'s hotspot.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorlocation_x(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                Gcregcursorlocation_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregcursorlocation_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Y location of cursor\'s hotspot.  NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorlocation_y(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Gcregcursorlocation_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregcursorlocation_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregcursorlocation {
            #[inline(always)]
            fn default() -> Gcregcursorlocation {
                <crate::RegValueT<Gcregcursorlocation_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregcursorbackground_SPEC;
        impl crate::sealed::RegSpec for Gcregcursorbackground_SPEC {
            type DataType = u32;
        }

        #[doc = "Cursor Background Color Register.  The background color for Masked cursors.  NOTE.. This register is double buffered."]
        pub type Gcregcursorbackground = crate::RegValueT<Gcregcursorbackground_SPEC>;

        impl Gcregcursorbackground {
            #[doc = "Blue value. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorbackground_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregcursorbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Green value. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorbackground_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregcursorbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Red value. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorbackground_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregcursorbackground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorbackground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregcursorbackground {
            #[inline(always)]
            fn default() -> Gcregcursorbackground {
                <crate::RegValueT<Gcregcursorbackground_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregcursorforeground_SPEC;
        impl crate::sealed::RegSpec for Gcregcursorforeground_SPEC {
            type DataType = u32;
        }

        #[doc = "Cursor Foreground Color Register.  The foreground color for Masked cursors.  NOTE.. This register is double buffered."]
        pub type Gcregcursorforeground = crate::RegValueT<Gcregcursorforeground_SPEC>;

        impl Gcregcursorforeground {
            #[doc = "Blue value. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorforeground_blue(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregcursorforeground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorforeground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Green value. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorforeground_green(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregcursorforeground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorforeground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Red value. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregcursorforeground_red(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregcursorforeground_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregcursorforeground_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregcursorforeground {
            #[inline(always)]
            fn default() -> Gcregcursorforeground {
                <crate::RegValueT<Gcregcursorforeground_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdisplayintr_SPEC;
        impl crate::sealed::RegSpec for Gcregdisplayintr_SPEC {
            type DataType = u32;
        }

        #[doc = "Display Interrupt Register.  This is the interrupt register for the Display.  This register will automatically clear after a read.  The interrupt bit is set when the current frame buffer  is used up. The interrupt signal will be pulled up only  when the interrupt enable bit in register  gcregDisplayIntrEnable is enabled. READ ONLY. When the access comes from a debugger (HMASTER\\[0\\] == 1), the clear by read function is disabled."]
        pub type Gcregdisplayintr = crate::RegValueT<Gcregdisplayintr_SPEC>;

        impl Gcregdisplayintr {
            #[doc = "Display0 interrupt"]
            #[inline(always)]
            pub fn gcregdisplayintr_disp0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Gcregdisplayintr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Gcregdisplayintr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Display0 DBI configure error"]
            #[inline(always)]
            pub fn gcregdisplayintr_disp0_dbi_cfg_error(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Gcregdisplayintr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,Gcregdisplayintr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Panel underflow intr."]
            #[inline(always)]
            pub fn gcregdisplayintr_panel_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Gcregdisplayintr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<29,1,0,Gcregdisplayintr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Soft reset done"]
            #[inline(always)]
            pub fn gcregdisplayintr_soft_reset_done(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Gcregdisplayintr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<30,1,0,Gcregdisplayintr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Bus error"]
            #[inline(always)]
            pub fn gcregdisplayintr_bus_error(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Gcregdisplayintr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,Gcregdisplayintr_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Gcregdisplayintr {
            #[inline(always)]
            fn default() -> Gcregdisplayintr {
                <crate::RegValueT<Gcregdisplayintr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdisplayintrenable_SPEC;
        impl crate::sealed::RegSpec for Gcregdisplayintrenable_SPEC {
            type DataType = u32;
        }

        #[doc = "Display Interrupt Enable Register.  The interrupt enable register for display_0 (and display_1  if present).  NOTE.. Interrupt enable for register gcregDisplayIntr.  NOTE.. This register is double buffered."]
        pub type Gcregdisplayintrenable = crate::RegValueT<Gcregdisplayintrenable_SPEC>;

        impl Gcregdisplayintrenable {
            #[doc = "Display0 interrupt enable NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdisplayintrenable_disp0(
                self,
            ) -> crate::common::RegisterFieldBool<
                0,
                1,
                0,
                Gcregdisplayintrenable_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    0,
                    1,
                    0,
                    Gcregdisplayintrenable_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Display0 DBI configure error enable NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdisplayintrenable_disp0_dbi_cfg_error(
                self,
            ) -> crate::common::RegisterFieldBool<
                12,
                1,
                0,
                Gcregdisplayintrenable_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    12,
                    1,
                    0,
                    Gcregdisplayintrenable_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Panel underflow intr enable. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdisplayintrenable_panel_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<
                29,
                1,
                0,
                Gcregdisplayintrenable_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    29,
                    1,
                    0,
                    Gcregdisplayintrenable_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Soft reset done enable NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdisplayintrenable_soft_reset_done(
                self,
            ) -> crate::common::RegisterFieldBool<
                30,
                1,
                0,
                Gcregdisplayintrenable_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    30,
                    1,
                    0,
                    Gcregdisplayintrenable_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Bus error enable NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdisplayintrenable_bus_error(
                self,
            ) -> crate::common::RegisterFieldBool<
                31,
                1,
                0,
                Gcregdisplayintrenable_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    31,
                    1,
                    0,
                    Gcregdisplayintrenable_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdisplayintrenable {
            #[inline(always)]
            fn default() -> Gcregdisplayintrenable {
                <crate::RegValueT<Gcregdisplayintrenable_SPEC> as RegisterValue<_>>::new(1073741824)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdbiconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregdbiconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI Configuration Register.  Configuration register for DBI output."]
        pub type Gcregdbiconfig = crate::RegValueT<Gcregdbiconfig_SPEC>;

        impl Gcregdbiconfig {
            #[doc = "DBI Type select"]
            #[inline(always)]
            pub fn gcregdbiconfig_dbi_type(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                gcregdbiconfig::GcregdbiconfigDbiType,
                gcregdbiconfig::GcregdbiconfigDbiType,
                Gcregdbiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    gcregdbiconfig::GcregdbiconfigDbiType,
                    gcregdbiconfig::GcregdbiconfigDbiType,
                    Gcregdbiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "DBI interface data format. Refer to DBI specification section  on Interface Color Coding for detail."]
            #[inline(always)]
            pub fn gcregdbiconfig_dbi_data_format(
                self,
            ) -> crate::common::RegisterField<
                2,
                0xf,
                1,
                0,
                gcregdbiconfig::GcregdbiconfigDbiDataFormat,
                gcregdbiconfig::GcregdbiconfigDbiDataFormat,
                Gcregdbiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0xf,
                    1,
                    0,
                    gcregdbiconfig::GcregdbiconfigDbiDataFormat,
                    gcregdbiconfig::GcregdbiconfigDbiDataFormat,
                    Gcregdbiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Output bus select"]
            #[inline(always)]
            pub fn gcregdbiconfig_bus_output_sel(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x1,
                1,
                0,
                gcregdbiconfig::GcregdbiconfigBusOutputSel,
                gcregdbiconfig::GcregdbiconfigBusOutputSel,
                Gcregdbiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x1,
                    1,
                    0,
                    gcregdbiconfig::GcregdbiconfigBusOutputSel,
                    gcregdbiconfig::GcregdbiconfigBusOutputSel,
                    Gcregdbiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Time unit for AC characteristics"]
            #[inline(always)]
            pub fn gcregdbiconfig_dbi_ac_time_unit(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdbiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Options for DBI Type C Interface Read/Write Sequence;  0: Option 1;  1: Option 2;  2: Option 3."]
            #[inline(always)]
            pub fn gcregdbiconfig_dbi_typec_opt(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3,
                1,
                0,
                u8,
                u8,
                Gcregdbiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdbiconfig {
            #[inline(always)]
            fn default() -> Gcregdbiconfig {
                <crate::RegValueT<Gcregdbiconfig_SPEC> as RegisterValue<_>>::new(64)
            }
        }
        pub mod gcregdbiconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdbiconfigDbiType_SPEC;
            pub type GcregdbiconfigDbiType =
                crate::EnumBitfieldStruct<u8, GcregdbiconfigDbiType_SPEC>;
            impl GcregdbiconfigDbiType {
                #[doc = "(none)"]
                pub const TYPE_AFIXED_E: Self = Self::new(0);

                #[doc = "(none)"]
                pub const TYPE_ACLOCK_E: Self = Self::new(1);

                #[doc = "(none)"]
                pub const TYPE_B: Self = Self::new(2);

                #[doc = "(none)"]
                pub const TYPE_C: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdbiconfigDbiDataFormat_SPEC;
            pub type GcregdbiconfigDbiDataFormat =
                crate::EnumBitfieldStruct<u8, GcregdbiconfigDbiDataFormat_SPEC>;
            impl GcregdbiconfigDbiDataFormat {
                #[doc = "(none)"]
                pub const D_8_R_3_G_3_B_2: Self = Self::new(0);

                #[doc = "(none)"]
                pub const D_8_R_4_G_4_B_4: Self = Self::new(1);

                #[doc = "(none)"]
                pub const D_8_R_5_G_6_B_5: Self = Self::new(2);

                #[doc = "(none)"]
                pub const D_8_R_6_G_6_B_6: Self = Self::new(3);

                #[doc = "(none)"]
                pub const D_8_R_8_G_8_B_8: Self = Self::new(4);

                #[doc = "(none)"]
                pub const D_9_R_6_G_6_B_6: Self = Self::new(5);

                #[doc = "(none)"]
                pub const D_16_R_3_G_3_B_2: Self = Self::new(6);

                #[doc = "(none)"]
                pub const D_16_R_4_G_4_B_4: Self = Self::new(7);

                #[doc = "(none)"]
                pub const D_16_R_5_G_6_B_5: Self = Self::new(8);

                #[doc = "(none)"]
                pub const D_16_R_6_G_6_B_6_OP_1: Self = Self::new(9);

                #[doc = "(none)"]
                pub const D_16_R_6_G_6_B_6_OP_2: Self = Self::new(10);

                #[doc = "(none)"]
                pub const D_16_R_8_G_8_B_8_OP_1: Self = Self::new(11);

                #[doc = "(none)"]
                pub const D_16_R_8_G_8_B_8_OP_2: Self = Self::new(12);

                #[doc = "(none)"]
                pub const D_1_R_5_G_6_B_5: Self = Self::new(13);

                #[doc = "(none)"]
                pub const D_1_R_8_G_8_B_8: Self = Self::new(14);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdbiconfigBusOutputSel_SPEC;
            pub type GcregdbiconfigBusOutputSel =
                crate::EnumBitfieldStruct<u8, GcregdbiconfigBusOutputSel_SPEC>;
            impl GcregdbiconfigBusOutputSel {
                #[doc = "(none)"]
                pub const DPI: Self = Self::new(0);

                #[doc = "(none)"]
                pub const DBI: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdbiifreset_SPEC;
        impl crate::sealed::RegSpec for Gcregdbiifreset_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI Reset Register.  Reset DBI interface to idle state. WRITE ONLY."]
        pub type Gcregdbiifreset = crate::RegValueT<Gcregdbiifreset_SPEC>;

        impl Gcregdbiifreset {
            #[doc = "Reset DBI interface to idle state"]
            #[inline(always)]
            pub fn gcregdbiifreset_dbi_if_level_reset(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregdbiifreset::GcregdbiifresetDbiIfLevelReset,
                gcregdbiifreset::GcregdbiifresetDbiIfLevelReset,
                Gcregdbiifreset_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregdbiifreset::GcregdbiifresetDbiIfLevelReset,
                    gcregdbiifreset::GcregdbiifresetDbiIfLevelReset,
                    Gcregdbiifreset_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdbiifreset {
            #[inline(always)]
            fn default() -> Gcregdbiifreset {
                <crate::RegValueT<Gcregdbiifreset_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregdbiifreset {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdbiifresetDbiIfLevelReset_SPEC;
            pub type GcregdbiifresetDbiIfLevelReset =
                crate::EnumBitfieldStruct<u8, GcregdbiifresetDbiIfLevelReset_SPEC>;
            impl GcregdbiifresetDbiIfLevelReset {
                #[doc = "(none)"]
                pub const RESET: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdbiwrchar1_SPEC;
        impl crate::sealed::RegSpec for Gcregdbiwrchar1_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI Write AC Characteristics 1 Register.  DBI write AC characteristics definition register 1"]
        pub type Gcregdbiwrchar1 = crate::RegValueT<Gcregdbiwrchar1_SPEC>;

        impl Gcregdbiwrchar1 {
            #[doc = "Single write period duration. Cycle number=Setting*(DbiAcTimeUnit+1).  This field must be no less than 3."]
            #[inline(always)]
            pub fn gcregdbiwrchar1_dbi_wr_period(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregdbiwrchar1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiwrchar1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle number=Setting*(DbiAcTimeUnit+1).  0: When Type A Fixed E mode: Not used.  1: When Type A Clock E mode: Time to assert E.  2: When Type B mode: Time to assert WRX."]
            #[inline(always)]
            pub fn gcregdbiwrchar1_dbi_wr_eor_wr_assert(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdbiwrchar1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiwrchar1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle number=Setting*(DbiAcTimeUnit+1).  0: When Type A Fixed E mode: Time to assert CSX.  1: When Type A Clock E mode: Not used.  2: When Type B mode: Time to assert CSX."]
            #[inline(always)]
            pub fn gcregdbiwrchar1_dbi_wr_cs_assert(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdbiwrchar1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiwrchar1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdbiwrchar1 {
            #[inline(always)]
            fn default() -> Gcregdbiwrchar1 {
                <crate::RegValueT<Gcregdbiwrchar1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdbiwrchar2_SPEC;
        impl crate::sealed::RegSpec for Gcregdbiwrchar2_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI Write AC Characteristics 2 Register.  DBI write AC characteristics definition register 2"]
        pub type Gcregdbiwrchar2 = crate::RegValueT<Gcregdbiwrchar2_SPEC>;

        impl Gcregdbiwrchar2 {
            #[doc = "Cycle number=Setting*(DbiAcTimeUnit+1).  0: When Type A Fixed E mode: Not used.  1: When type A Clock E mode: Time to de-assert E.  2: When Type B mode: Time to de-assert WRX."]
            #[inline(always)]
            pub fn gcregdbiwrchar2_dbi_wr_eor_wr_de_asrt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregdbiwrchar2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiwrchar2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle number=Setting*(DbiAcTimeUnit+1).  0: When type A fixed E mode: Time to de-assert CSX.  1: When type A clock E mode: Not used.  2: When type B mode: Time to de-assert CSX."]
            #[inline(always)]
            pub fn gcregdbiwrchar2_dbi_wr_cs_de_asrt(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregdbiwrchar2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbiwrchar2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdbiwrchar2 {
            #[inline(always)]
            fn default() -> Gcregdbiwrchar2 {
                <crate::RegValueT<Gcregdbiwrchar2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdbicmd_SPEC;
        impl crate::sealed::RegSpec for Gcregdbicmd_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI Command Control Register.  DBI Command in/out port. Writes to this register will send  command/data to the DBI port. WRITE ONLY."]
        pub type Gcregdbicmd = crate::RegValueT<Gcregdbicmd_SPEC>;

        impl Gcregdbicmd {
            #[doc = "The type of data contained in this word is specified using  DBI_COMMANDFLAG\\[bits 31:30\\].  For Type C Options 1 and 2:  DBI_COMMAND_WORD\\[8\\] is used to indicate the polarity of D/CX.  DBI_COMMAND_WORD\\[8\\] = 0 indicates DBI_COMMAND_WORD\\[7:0\\] is COMMAND WORD.  DBI_COMMAND_WORD\\[8\\] = 1 indicates DBI_COMMAND_WORD\\[7:0\\] is DATA WORD."]
            #[inline(always)]
            pub fn gcregdbicmd_dbi_command_word(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Gcregdbicmd_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdbicmd_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }

            #[doc = "DBI command flag."]
            #[inline(always)]
            pub fn gcregdbicmd_dbi_commandflag(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                gcregdbicmd::GcregdbicmdDbiCommandflag,
                gcregdbicmd::GcregdbicmdDbiCommandflag,
                Gcregdbicmd_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    gcregdbicmd::GcregdbicmdDbiCommandflag,
                    gcregdbicmd::GcregdbicmdDbiCommandflag,
                    Gcregdbicmd_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdbicmd {
            #[inline(always)]
            fn default() -> Gcregdbicmd {
                <crate::RegValueT<Gcregdbicmd_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregdbicmd {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdbicmdDbiCommandflag_SPEC;
            pub type GcregdbicmdDbiCommandflag =
                crate::EnumBitfieldStruct<u8, GcregdbicmdDbiCommandflag_SPEC>;
            impl GcregdbicmdDbiCommandflag {
                #[doc = "//DBI_COMMAND_WORD will contain an address."]
                pub const ADDRESS: Self = Self::new(0);

                #[doc = "//Starts a write. Contents of DBI_COMMAND_WORD are ignored."]
                pub const WRITE_MEM_START: Self = Self::new(1);

                #[doc = "//DBI_COMMAND_WORD will contain a parameter or data."]
                pub const PARAMETER_OR_DATA: Self = Self::new(2);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdpiconfig_SPEC;
        impl crate::sealed::RegSpec for Gcregdpiconfig_SPEC {
            type DataType = u32;
        }

        #[doc = "DPI Configuration Register.  The configuration register for DPI output.  NOTE.. This register is double buffered."]
        pub type Gcregdpiconfig = crate::RegValueT<Gcregdpiconfig_SPEC>;

        impl Gcregdpiconfig {
            #[doc = "DPI interface data format. Refer to DPI specification section for Interface Color Coding\' for detail. NOTE: This field is double buffered."]
            #[inline(always)]
            pub fn gcregdpiconfig_dpi_data_format(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                gcregdpiconfig::GcregdpiconfigDpiDataFormat,
                gcregdpiconfig::GcregdpiconfigDpiDataFormat,
                Gcregdpiconfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    gcregdpiconfig::GcregdpiconfigDpiDataFormat,
                    gcregdpiconfig::GcregdpiconfigDpiDataFormat,
                    Gcregdpiconfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdpiconfig {
            #[inline(always)]
            fn default() -> Gcregdpiconfig {
                <crate::RegValueT<Gcregdpiconfig_SPEC> as RegisterValue<_>>::new(5)
            }
        }
        pub mod gcregdpiconfig {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdpiconfigDpiDataFormat_SPEC;
            pub type GcregdpiconfigDpiDataFormat =
                crate::EnumBitfieldStruct<u8, GcregdpiconfigDpiDataFormat_SPEC>;
            impl GcregdpiconfigDpiDataFormat {
                #[doc = "(none)"]
                pub const D_16_CFG_1: Self = Self::new(0);

                #[doc = "(none)"]
                pub const D_16_CFG_2: Self = Self::new(1);

                #[doc = "(none)"]
                pub const D_16_CFG_3: Self = Self::new(2);

                #[doc = "(none)"]
                pub const D_18_CFG_1: Self = Self::new(3);

                #[doc = "(none)"]
                pub const D_18_CFG_2: Self = Self::new(4);

                #[doc = "(none)"]
                pub const D_24: Self = Self::new(5);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdbitypeccfg_SPEC;
        impl crate::sealed::RegSpec for Gcregdbitypeccfg_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI Type C Timing Control Register.  DBI Type C write timing definition."]
        pub type Gcregdbitypeccfg = crate::RegValueT<Gcregdbitypeccfg_SPEC>;

        impl Gcregdbitypeccfg {
            #[doc = "Divide counter for Tas (address setup time). Specifies how many sdaClk cycles in Tas phase.  DCX Tas means number of DBI_AC_TIME_UNIT of sdaClk to be ahead of scl.  Only works for DBI TYPE C Option3. Option1/2 will ignore this setting.  This field needs to be at least 1."]
            #[inline(always)]
            pub fn gcregdbitypeccfg_tas(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdbitypeccfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbitypeccfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Divide counter for Twrl (SCL L duration (write)). Specifies how many sdaClk cycles in Twrl phase.  SCL Twrl means number of DBI_AC_TIME_UNIT of sdaClk for scl staying low This field needs to be at least 1."]
            #[inline(always)]
            pub fn gcregdbitypeccfg_scl_twrl(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregdbitypeccfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbitypeccfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Divide counter for Twrh (SCL H duration (write)). Specifies how many sdaClk cycles in Twrh phase.  SCL Twrh means number of DBI_AC_TIME_UNIT of sdaClk for scl staying high.  This field need to be at least 1."]
            #[inline(always)]
            pub fn gcregdbitypeccfg_scl_twrh(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregdbitypeccfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdbitypeccfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdbitypeccfg {
            #[inline(always)]
            fn default() -> Gcregdbitypeccfg {
                <crate::RegValueT<Gcregdbitypeccfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdcstatus_SPEC;
        impl crate::sealed::RegSpec for Gcregdcstatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Display Controller Status Register. READ ONLY."]
        pub type Gcregdcstatus = crate::RegValueT<Gcregdcstatus_SPEC>;

        impl Gcregdcstatus {
            #[doc = "DBI Type C afifo full."]
            #[inline(always)]
            pub fn gcregdcstatus_dbi_typec_fifo_full(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Gcregdcstatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Gcregdcstatus_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Gcregdcstatus {
            #[inline(always)]
            fn default() -> Gcregdcstatus {
                <crate::RegValueT<Gcregdcstatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregsrcconfigendian_SPEC;
        impl crate::sealed::RegSpec for Gcregsrcconfigendian_SPEC {
            type DataType = u32;
        }

        #[doc = "Endian control."]
        pub type Gcregsrcconfigendian = crate::RegValueT<Gcregsrcconfigendian_SPEC>;

        impl Gcregsrcconfigendian {
            #[doc = "Control source endian."]
            #[inline(always)]
            pub fn gcregsrcconfigendian_control(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                gcregsrcconfigendian::GcregsrcconfigendianControl,
                gcregsrcconfigendian::GcregsrcconfigendianControl,
                Gcregsrcconfigendian_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    gcregsrcconfigendian::GcregsrcconfigendianControl,
                    gcregsrcconfigendian::GcregsrcconfigendianControl,
                    Gcregsrcconfigendian_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregsrcconfigendian {
            #[inline(always)]
            fn default() -> Gcregsrcconfigendian {
                <crate::RegValueT<Gcregsrcconfigendian_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregsrcconfigendian {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregsrcconfigendianControl_SPEC;
            pub type GcregsrcconfigendianControl =
                crate::EnumBitfieldStruct<u8, GcregsrcconfigendianControl_SPEC>;
            impl GcregsrcconfigendianControl {
                #[doc = "No swapping."]
                pub const NO_SWAP: Self = Self::new(0);

                #[doc = "Swap at 16-bit boundary: 0123 to 1032."]
                pub const SWAP_WORD: Self = Self::new(1);

                #[doc = "Swap at 32-bit boundary: 0123 to 3210."]
                pub const SWAP_DWORD: Self = Self::new(2);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregsoftreset_SPEC;
        impl crate::sealed::RegSpec for Gcregsoftreset_SPEC {
            type DataType = u32;
        }

        #[doc = "Soft reset. WRITE ONLY."]
        pub type Gcregsoftreset = crate::RegValueT<Gcregsoftreset_SPEC>;

        impl Gcregsoftreset {
            #[doc = "Writing a one in this register will force a soft reset of the display controller."]
            #[inline(always)]
            pub fn gcregsoftreset_reset(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcregsoftreset::GcregsoftresetReset,
                gcregsoftreset::GcregsoftresetReset,
                Gcregsoftreset_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcregsoftreset::GcregsoftresetReset,
                    gcregsoftreset::GcregsoftresetReset,
                    Gcregsoftreset_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregsoftreset {
            #[inline(always)]
            fn default() -> Gcregsoftreset {
                <crate::RegValueT<Gcregsoftreset_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregsoftreset {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregsoftresetReset_SPEC;
            pub type GcregsoftresetReset = crate::EnumBitfieldStruct<u8, GcregsoftresetReset_SPEC>;
            impl GcregsoftresetReset {
                #[doc = "(none)"]
                pub const RESET: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdccontrol_SPEC;
        impl crate::sealed::RegSpec for Gcregdccontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Control register."]
        pub type Gcregdccontrol = crate::RegValueT<Gcregdccontrol_SPEC>;

        impl Gcregdccontrol {
            #[doc = "Enable or disable the debug register."]
            #[inline(always)]
            pub fn gcregdccontrol_debug_register(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1,
                1,
                0,
                gcregdccontrol::GcregdccontrolDebugRegister,
                gcregdccontrol::GcregdccontrolDebugRegister,
                Gcregdccontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1,
                    1,
                    0,
                    gcregdccontrol::GcregdccontrolDebugRegister,
                    gcregdccontrol::GcregdccontrolDebugRegister,
                    Gcregdccontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable or disable ram clock gating."]
            #[inline(always)]
            pub fn gcregdccontrol_ram_clock_gating(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x1,
                1,
                0,
                gcregdccontrol::GcregdccontrolRamClockGating,
                gcregdccontrol::GcregdccontrolRamClockGating,
                Gcregdccontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x1,
                    1,
                    0,
                    gcregdccontrol::GcregdccontrolRamClockGating,
                    gcregdccontrol::GcregdccontrolRamClockGating,
                    Gcregdccontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdccontrol {
            #[inline(always)]
            fn default() -> Gcregdccontrol {
                <crate::RegValueT<Gcregdccontrol_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcregdccontrol {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdccontrolDebugRegister_SPEC;
            pub type GcregdccontrolDebugRegister =
                crate::EnumBitfieldStruct<u8, GcregdccontrolDebugRegister_SPEC>;
            impl GcregdccontrolDebugRegister {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcregdccontrolRamClockGating_SPEC;
            pub type GcregdccontrolRamClockGating =
                crate::EnumBitfieldStruct<u8, GcregdccontrolRamClockGating_SPEC>;
            impl GcregdccontrolRamClockGating {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregregistertimingcontrol_SPEC;
        impl crate::sealed::RegSpec for Gcregregistertimingcontrol_SPEC {
            type DataType = u32;
        }

        #[doc = "Timing control register."]
        pub type Gcregregistertimingcontrol = crate::RegValueT<Gcregregistertimingcontrol_SPEC>;

        impl Gcregregistertimingcontrol {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_for_pf1p(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_for_rf2p(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_fast_rtc(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_fast_wtc(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_power_down(
                self,
            ) -> crate::common::RegisterFieldBool<
                20,
                1,
                0,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    20,
                    1,
                    0,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_deep_sleep(
                self,
            ) -> crate::common::RegisterFieldBool<
                21,
                1,
                0,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    21,
                    1,
                    0,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregregistertimingcontrol_light_sleep(
                self,
            ) -> crate::common::RegisterFieldBool<
                22,
                1,
                0,
                Gcregregistertimingcontrol_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterFieldBool::<
                    22,
                    1,
                    0,
                    Gcregregistertimingcontrol_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregregistertimingcontrol {
            #[inline(always)]
            fn default() -> Gcregregistertimingcontrol {
                <crate::RegValueT<Gcregregistertimingcontrol_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugcounterselect_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugcounterselect_SPEC {
            type DataType = u32;
        }

        #[doc = "Debug Counter Select Register."]
        pub type Gcregdebugcounterselect = crate::RegValueT<Gcregdebugcounterselect_SPEC>;

        impl Gcregdebugcounterselect {
            #[doc = "Write a value to this field to pick up from 0~255 counters.  Then the counter will be in gcregDebugCounterValue."]
            #[inline(always)]
            pub fn gcregdebugcounterselect_select(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Gcregdebugcounterselect_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdebugcounterselect_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugcounterselect {
            #[inline(always)]
            fn default() -> Gcregdebugcounterselect {
                <crate::RegValueT<Gcregdebugcounterselect_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugcountervalue_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugcountervalue_SPEC {
            type DataType = u32;
        }

        #[doc = "Debug Counter Value Register.  Debug Counter Value as specified in gcregDebugCounterSelect. READ ONLY"]
        pub type Gcregdebugcountervalue = crate::RegValueT<Gcregdebugcountervalue_SPEC>;

        impl Gcregdebugcountervalue {
            #[doc = "Selected debug counter value"]
            #[inline(always)]
            pub fn gcregdebugcountervalue_value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugcountervalue_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugcountervalue_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugcountervalue {
            #[inline(always)]
            fn default() -> Gcregdebugcountervalue {
                <crate::RegValueT<Gcregdebugcountervalue_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcreglayerclockgate_SPEC;
        impl crate::sealed::RegSpec for Gcreglayerclockgate_SPEC {
            type DataType = u32;
        }

        #[doc = "Layer clock gater Register. disable video/overlay0/overlay1 clock gater"]
        pub type Gcreglayerclockgate = crate::RegValueT<Gcreglayerclockgate_SPEC>;

        impl Gcreglayerclockgate {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcreglayerclockgate_disable_video_clk(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                gcreglayerclockgate::GcreglayerclockgateDisableVideoClk,
                gcreglayerclockgate::GcreglayerclockgateDisableVideoClk,
                Gcreglayerclockgate_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    gcreglayerclockgate::GcreglayerclockgateDisableVideoClk,
                    gcreglayerclockgate::GcreglayerclockgateDisableVideoClk,
                    Gcreglayerclockgate_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcreglayerclockgate_disable_overlay0_clk(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                gcreglayerclockgate::GcreglayerclockgateDisableOverlay0Clk,
                gcreglayerclockgate::GcreglayerclockgateDisableOverlay0Clk,
                Gcreglayerclockgate_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    gcreglayerclockgate::GcreglayerclockgateDisableOverlay0Clk,
                    gcreglayerclockgate::GcreglayerclockgateDisableOverlay0Clk,
                    Gcreglayerclockgate_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcreglayerclockgate_disable_overlay1_clk(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x1,
                1,
                0,
                gcreglayerclockgate::GcreglayerclockgateDisableOverlay1Clk,
                gcreglayerclockgate::GcreglayerclockgateDisableOverlay1Clk,
                Gcreglayerclockgate_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x1,
                    1,
                    0,
                    gcreglayerclockgate::GcreglayerclockgateDisableOverlay1Clk,
                    gcreglayerclockgate::GcreglayerclockgateDisableOverlay1Clk,
                    Gcreglayerclockgate_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcreglayerclockgate {
            #[inline(always)]
            fn default() -> Gcreglayerclockgate {
                <crate::RegValueT<Gcreglayerclockgate_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod gcreglayerclockgate {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcreglayerclockgateDisableVideoClk_SPEC;
            pub type GcreglayerclockgateDisableVideoClk =
                crate::EnumBitfieldStruct<u8, GcreglayerclockgateDisableVideoClk_SPEC>;
            impl GcreglayerclockgateDisableVideoClk {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcreglayerclockgateDisableOverlay0Clk_SPEC;
            pub type GcreglayerclockgateDisableOverlay0Clk =
                crate::EnumBitfieldStruct<u8, GcreglayerclockgateDisableOverlay0Clk_SPEC>;
            impl GcreglayerclockgateDisableOverlay0Clk {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GcreglayerclockgateDisableOverlay1Clk_SPEC;
            pub type GcreglayerclockgateDisableOverlay1Clk =
                crate::EnumBitfieldStruct<u8, GcreglayerclockgateDisableOverlay1Clk_SPEC>;
            impl GcreglayerclockgateDisableOverlay1Clk {
                #[doc = "(none)"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotvideoreq_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotvideoreq_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count video current frame number of requested burst. READ ONLY"]
        pub type Gcregdebugtotvideoreq = crate::RegValueT<Gcregdebugtotvideoreq_SPEC>;

        impl Gcregdebugtotvideoreq {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotvideoreq_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotvideoreq_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotvideoreq_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotvideoreq {
            #[inline(always)]
            fn default() -> Gcregdebugtotvideoreq {
                <crate::RegValueT<Gcregdebugtotvideoreq_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstvideoreq_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstvideoreq_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count video last frame number of requested burst. READ ONLY"]
        pub type Gcregdebuglstvideoreq = crate::RegValueT<Gcregdebuglstvideoreq_SPEC>;

        impl Gcregdebuglstvideoreq {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstvideoreq_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstvideoreq_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstvideoreq_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstvideoreq {
            #[inline(always)]
            fn default() -> Gcregdebuglstvideoreq {
                <crate::RegValueT<Gcregdebuglstvideoreq_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotvideorrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotvideorrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count video current frame number of returned burst. READ ONLY"]
        pub type Gcregdebugtotvideorrb = crate::RegValueT<Gcregdebugtotvideorrb_SPEC>;

        impl Gcregdebugtotvideorrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotvideorrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotvideorrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotvideorrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotvideorrb {
            #[inline(always)]
            fn default() -> Gcregdebugtotvideorrb {
                <crate::RegValueT<Gcregdebugtotvideorrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstvideorrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstvideorrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count video last frame number of returned burst. READ ONLY"]
        pub type Gcregdebuglstvideorrb = crate::RegValueT<Gcregdebuglstvideorrb_SPEC>;

        impl Gcregdebuglstvideorrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstvideorrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstvideorrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstvideorrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstvideorrb {
            #[inline(always)]
            fn default() -> Gcregdebuglstvideorrb {
                <crate::RegValueT<Gcregdebuglstvideorrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotoverlay0Req_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotoverlay0Req_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay0 current frame number of requested burst. READ ONLY"]
        pub type Gcregdebugtotoverlay0Req = crate::RegValueT<Gcregdebugtotoverlay0Req_SPEC>;

        impl Gcregdebugtotoverlay0Req {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotoverlay0req_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotoverlay0Req_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotoverlay0Req_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotoverlay0Req {
            #[inline(always)]
            fn default() -> Gcregdebugtotoverlay0Req {
                <crate::RegValueT<Gcregdebugtotoverlay0Req_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstoverlay0Req_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstoverlay0Req_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay0 last frame number of requested burst. READ ONLY"]
        pub type Gcregdebuglstoverlay0Req = crate::RegValueT<Gcregdebuglstoverlay0Req_SPEC>;

        impl Gcregdebuglstoverlay0Req {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstoverlay0req_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstoverlay0Req_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstoverlay0Req_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstoverlay0Req {
            #[inline(always)]
            fn default() -> Gcregdebuglstoverlay0Req {
                <crate::RegValueT<Gcregdebuglstoverlay0Req_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotoverlay0Rrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotoverlay0Rrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay0 current frame number of returned burst. READ ONLY"]
        pub type Gcregdebugtotoverlay0Rrb = crate::RegValueT<Gcregdebugtotoverlay0Rrb_SPEC>;

        impl Gcregdebugtotoverlay0Rrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotoverlay0rrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotoverlay0Rrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotoverlay0Rrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotoverlay0Rrb {
            #[inline(always)]
            fn default() -> Gcregdebugtotoverlay0Rrb {
                <crate::RegValueT<Gcregdebugtotoverlay0Rrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstoverlay0Rrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstoverlay0Rrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay0 last frame number of returned burst. READ ONLY"]
        pub type Gcregdebuglstoverlay0Rrb = crate::RegValueT<Gcregdebuglstoverlay0Rrb_SPEC>;

        impl Gcregdebuglstoverlay0Rrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstoverlay0rrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstoverlay0Rrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstoverlay0Rrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstoverlay0Rrb {
            #[inline(always)]
            fn default() -> Gcregdebuglstoverlay0Rrb {
                <crate::RegValueT<Gcregdebuglstoverlay0Rrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotoverlay1Req_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotoverlay1Req_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay1 current frame number of requested burst. READ ONLY"]
        pub type Gcregdebugtotoverlay1Req = crate::RegValueT<Gcregdebugtotoverlay1Req_SPEC>;

        impl Gcregdebugtotoverlay1Req {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotoverlay1req_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotoverlay1Req_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotoverlay1Req_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotoverlay1Req {
            #[inline(always)]
            fn default() -> Gcregdebugtotoverlay1Req {
                <crate::RegValueT<Gcregdebugtotoverlay1Req_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstoverlay1Req_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstoverlay1Req_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay1 last frame number of requested burst. READ ONLY"]
        pub type Gcregdebuglstoverlay1Req = crate::RegValueT<Gcregdebuglstoverlay1Req_SPEC>;

        impl Gcregdebuglstoverlay1Req {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstoverlay1req_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstoverlay1Req_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstoverlay1Req_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstoverlay1Req {
            #[inline(always)]
            fn default() -> Gcregdebuglstoverlay1Req {
                <crate::RegValueT<Gcregdebuglstoverlay1Req_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotoverlay1Rrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotoverlay1Rrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay1 current frame number of returned burst. READ ONLY"]
        pub type Gcregdebugtotoverlay1Rrb = crate::RegValueT<Gcregdebugtotoverlay1Rrb_SPEC>;

        impl Gcregdebugtotoverlay1Rrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotoverlay1rrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotoverlay1Rrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotoverlay1Rrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotoverlay1Rrb {
            #[inline(always)]
            fn default() -> Gcregdebugtotoverlay1Rrb {
                <crate::RegValueT<Gcregdebugtotoverlay1Rrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstoverlay1Rrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstoverlay1Rrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count overlay1 last frame number of returned burst. READ ONLY"]
        pub type Gcregdebuglstoverlay1Rrb = crate::RegValueT<Gcregdebuglstoverlay1Rrb_SPEC>;

        impl Gcregdebuglstoverlay1Rrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstoverlay1rrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstoverlay1Rrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstoverlay1Rrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstoverlay1Rrb {
            #[inline(always)]
            fn default() -> Gcregdebuglstoverlay1Rrb {
                <crate::RegValueT<Gcregdebuglstoverlay1Rrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotcursorreq_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotcursorreq_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count cursor current frame number of requested burst. READ ONLY"]
        pub type Gcregdebugtotcursorreq = crate::RegValueT<Gcregdebugtotcursorreq_SPEC>;

        impl Gcregdebugtotcursorreq {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotcursorreq_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotcursorreq_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotcursorreq_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotcursorreq {
            #[inline(always)]
            fn default() -> Gcregdebugtotcursorreq {
                <crate::RegValueT<Gcregdebugtotcursorreq_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstcursorreq_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstcursorreq_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count cursor last frame number of requested burst. READ ONLY"]
        pub type Gcregdebuglstcursorreq = crate::RegValueT<Gcregdebuglstcursorreq_SPEC>;

        impl Gcregdebuglstcursorreq {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstcursorreq_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstcursorreq_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstcursorreq_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstcursorreq {
            #[inline(always)]
            fn default() -> Gcregdebuglstcursorreq {
                <crate::RegValueT<Gcregdebuglstcursorreq_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotcursorrrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotcursorrrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count cursor current frame number of returned burst. READ ONLY"]
        pub type Gcregdebugtotcursorrrb = crate::RegValueT<Gcregdebugtotcursorrrb_SPEC>;

        impl Gcregdebugtotcursorrrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotcursorrrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotcursorrrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotcursorrrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotcursorrrb {
            #[inline(always)]
            fn default() -> Gcregdebugtotcursorrrb {
                <crate::RegValueT<Gcregdebugtotcursorrrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstcursorrrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstcursorrrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count cursor last frame number of returned burst. READ ONLY"]
        pub type Gcregdebuglstcursorrrb = crate::RegValueT<Gcregdebuglstcursorrrb_SPEC>;

        impl Gcregdebuglstcursorrrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstcursorrrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstcursorrrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstcursorrrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstcursorrrb {
            #[inline(always)]
            fn default() -> Gcregdebuglstcursorrrb {
                <crate::RegValueT<Gcregdebuglstcursorrrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotdcreq_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotdcreq_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count DC current frame number of requested burst. READ ONLY"]
        pub type Gcregdebugtotdcreq = crate::RegValueT<Gcregdebugtotdcreq_SPEC>;

        impl Gcregdebugtotdcreq {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotdcreq_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotdcreq_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotdcreq_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotdcreq {
            #[inline(always)]
            fn default() -> Gcregdebugtotdcreq {
                <crate::RegValueT<Gcregdebugtotdcreq_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstdcreq_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstdcreq_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count DC last frame number of requested burst. READ ONLY"]
        pub type Gcregdebuglstdcreq = crate::RegValueT<Gcregdebuglstdcreq_SPEC>;

        impl Gcregdebuglstdcreq {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstdcreq_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstdcreq_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstdcreq_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstdcreq {
            #[inline(always)]
            fn default() -> Gcregdebuglstdcreq {
                <crate::RegValueT<Gcregdebuglstdcreq_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugtotdcrrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugtotdcrrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count DC current frame number of returned burst. READ ONLY"]
        pub type Gcregdebugtotdcrrb = crate::RegValueT<Gcregdebugtotdcrrb_SPEC>;

        impl Gcregdebugtotdcrrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebugtotdcrrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebugtotdcrrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebugtotdcrrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugtotdcrrb {
            #[inline(always)]
            fn default() -> Gcregdebugtotdcrrb {
                <crate::RegValueT<Gcregdebugtotdcrrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebuglstdcrrb_SPEC;
        impl crate::sealed::RegSpec for Gcregdebuglstdcrrb_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers.. count DC last frame number of returned burst. READ ONLY"]
        pub type Gcregdebuglstdcrrb = crate::RegValueT<Gcregdebuglstdcrrb_SPEC>;

        impl Gcregdebuglstdcrrb {
            #[doc = "(none)"]
            #[inline(always)]
            pub fn gcregdebuglstdcrrb_num(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Gcregdebuglstdcrrb_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Gcregdebuglstdcrrb_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebuglstdcrrb {
            #[inline(always)]
            fn default() -> Gcregdebuglstdcrrb {
                <crate::RegValueT<Gcregdebuglstdcrrb_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gcregdebugframeandmisflag_SPEC;
        impl crate::sealed::RegSpec for Gcregdebugframeandmisflag_SPEC {
            type DataType = u32;
        }

        #[doc = "debug registers. READ ONLY"]
        pub type Gcregdebugframeandmisflag = crate::RegValueT<Gcregdebugframeandmisflag_SPEC>;

        impl Gcregdebugframeandmisflag {
            #[doc = "debug registers: indicate DC current frame mismatch of request and rerurn back number"]
            #[inline(always)]
            pub fn gcregdebugframeandmisflag_current_mismatch_flag_total(
                self,
            ) -> crate::common::RegisterFieldBool<
                0,
                1,
                0,
                Gcregdebugframeandmisflag_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    0,
                    1,
                    0,
                    Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "debug registers: indicate each layer current frame mismatch of request and rerurn back number"]
            #[inline(always)]
            pub fn gcregdebugframeandmisflag_current_mismatch_flag(
                self,
            ) -> crate::common::RegisterField<
                1,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdebugframeandmisflag_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "debug registers: count DC current frame number"]
            #[inline(always)]
            pub fn gcregdebugframeandmisflag_current_frame_cnt(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x7ff,
                1,
                0,
                u16,
                u16,
                Gcregdebugframeandmisflag_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    5,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "debug registers: indicate DC last frame mismatch of request and rerurn back number"]
            #[inline(always)]
            pub fn gcregdebugframeandmisflag_last_mismatch_flag_total(
                self,
            ) -> crate::common::RegisterFieldBool<
                16,
                1,
                0,
                Gcregdebugframeandmisflag_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    16,
                    1,
                    0,
                    Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "debug registers: indicate each layer last frame mismatch of request and rerurn back number"]
            #[inline(always)]
            pub fn gcregdebugframeandmisflag_last_mismatch_flag(
                self,
            ) -> crate::common::RegisterField<
                17,
                0xf,
                1,
                0,
                u8,
                u8,
                Gcregdebugframeandmisflag_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    17,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "debug registers: count DC last frame number"]
            #[inline(always)]
            pub fn gcregdebugframeandmisflag_last_frame_cnt(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                Gcregdebugframeandmisflag_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    Gcregdebugframeandmisflag_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Gcregdebugframeandmisflag {
            #[inline(always)]
            fn default() -> Gcregdebugframeandmisflag {
                <crate::RegValueT<Gcregdebugframeandmisflag_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "MIPI-DSI Host Controller."]
#[non_exhaustive]
pub struct _GfxssMipidsi;

#[doc = "MIPI-DSI Host Controller."]
pub type GfxssMipidsi = &'static _GfxssMipidsi;

unsafe impl ::core::marker::Sync for _GfxssMipidsi {}
impl _GfxssMipidsi {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Platform IP standard configuration for MIPI-DSI."]
    #[inline(always)]
    pub const fn mxmipidsi(self) -> crate::gfxss::gfxss_mipidsi::GfxssMipidsiMxmipidsi {
        unsafe {
            crate::gfxss::gfxss_mipidsi::_GfxssMipidsiMxmipidsi::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "DSI Registers"]
    #[inline(always)]
    pub const fn dwcmipidsi(self) -> crate::gfxss::gfxss_mipidsi::GfxssMipidsiDwcmipidsi {
        unsafe {
            crate::gfxss::gfxss_mipidsi::_GfxssMipidsiDwcmipidsi::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }
}

unsafe impl AsPtr for _GfxssMipidsi {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod gfxss_mipidsi {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "Platform IP standard configuration for MIPI-DSI."]
    #[non_exhaustive]
    pub struct _GfxssMipidsiMxmipidsi;

    #[doc = "Platform IP standard configuration for MIPI-DSI."]
    pub type GfxssMipidsiMxmipidsi = &'static _GfxssMipidsiMxmipidsi;

    unsafe impl ::core::marker::Sync for _GfxssMipidsiMxmipidsi {}
    impl _GfxssMipidsiMxmipidsi {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "IP control."]
        #[inline(always)]
        pub const fn ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::Ctl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::Ctl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Clock control."]
        #[inline(always)]
        pub const fn clk_ctl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::ClkCtl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::ClkCtl_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(4usize))
            }
        }

        #[doc = "Interrupt status bits."]
        #[inline(always)]
        pub const fn intr(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::Intr_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::Intr_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(16usize))
            }
        }

        #[doc = "Interrupt set bits."]
        #[inline(always)]
        pub const fn intr_set(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::IntrSet_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::IntrSet_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(20usize))
            }
        }

        #[doc = "Interrupt mask bits."]
        #[inline(always)]
        pub const fn intr_mask(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::IntrMask_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::IntrMask_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(24usize))
            }
        }

        #[doc = "Interrupt masked bits."]
        #[inline(always)]
        pub const fn intr_masked(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::IntrMasked_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::IntrMasked_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(28usize))
            }
        }

        #[doc = "DPI command control."]
        #[inline(always)]
        pub const fn dpi_cmd(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::DpiCmd_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::DpiCmd_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(32usize))
            }
        }

        #[doc = "DBI command control."]
        #[inline(always)]
        pub const fn dbi_cmd(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::DbiCmd_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::DbiCmd_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(36usize))
            }
        }

        #[doc = "PHY frequency range selection."]
        #[inline(always)]
        pub const fn phy_freq_range(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_mxmipidsi::PhyFreqRange_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::PhyFreqRange_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(48usize))
            }
        }

        #[doc = "BIST control."]
        #[inline(always)]
        pub const fn bist(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::Bist_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::Bist_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(52usize))
            }
        }

        #[doc = "IO continuity test control."]
        #[inline(always)]
        pub const fn io_continuity_test(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_mxmipidsi::IoContinuityTest_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_mipidsi_mxmipidsi::IoContinuityTest_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(56usize))
            }
        }

        #[doc = "PLL-SoC interface configuration for Test."]
        #[inline(always)]
        pub const fn pll_test_config1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_mxmipidsi::PllTestConfig1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::PllTestConfig1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(60usize))
            }
        }

        #[doc = "PLL-SoC interface configuration for Test."]
        #[inline(always)]
        pub const fn pll_test_config2(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_mxmipidsi::PllTestConfig2_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::PllTestConfig2_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(64usize))
            }
        }

        #[doc = "PLL Test Observation bits."]
        #[inline(always)]
        pub const fn pll_test_obs1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::PllTestObs1_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::PllTestObs1_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(68usize))
            }
        }

        #[doc = "PLL Test Observation bits."]
        #[inline(always)]
        pub const fn pll_test_obs2(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_mxmipidsi::PllTestObs2_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_mxmipidsi::PllTestObs2_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(72usize))
            }
        }

        #[doc = "Low Power internal Loopback Test"]
        #[inline(always)]
        pub const fn lp_internal_loopback_test(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_mxmipidsi::LpInternalLoopbackTest_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_mipidsi_mxmipidsi::LpInternalLoopbackTest_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(76usize))
            }
        }
    }

    unsafe impl AsPtr for _GfxssMipidsiMxmipidsi {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod gfxss_mipidsi_mxmipidsi {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ctl_SPEC;
        impl crate::sealed::RegSpec for Ctl_SPEC {
            type DataType = u32;
        }

        #[doc = "IP control."]
        pub type Ctl = crate::RegValueT<Ctl_SPEC>;

        impl Ctl {
            #[doc = "IP enable bit. When disabled (value 0), the functional state of the core is reset. That includes the MMIO map of the core (access results in an AHB error response). Registers of this map are still accesible then."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct ClkCtl_SPEC;
        impl crate::sealed::RegSpec for ClkCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock control."]
        pub type ClkCtl = crate::RegValueT<ClkCtl_SPEC>;

        impl ClkCtl {
            #[doc = "Setup for DPHY configuration clock. Typical value is DIV2. Must only be set to DIV1 if the system clock is not faster than 52 MHz and has a duty cycle of 50 percent. Change only while IP is disabled."]
            #[inline(always)]
            pub fn clk_cfg(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                clk_ctl::ClkCfg,
                clk_ctl::ClkCfg,
                ClkCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    clk_ctl::ClkCfg,
                    clk_ctl::ClkCfg,
                    ClkCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ClkCtl {
            #[inline(always)]
            fn default() -> ClkCtl {
                <crate::RegValueT<ClkCtl_SPEC> as RegisterValue<_>>::new(1)
            }
        }
        pub mod clk_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ClkCfg_SPEC;
            pub type ClkCfg = crate::EnumBitfieldStruct<u8, ClkCfg_SPEC>;
            impl ClkCfg {
                #[doc = "System clock."]
                pub const SYS_DIV_1: Self = Self::new(0);

                #[doc = "System clock divided by 2. Enforces correct duty cycle for the configuration clock."]
                pub const SYS_DIV_2: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Intr_SPEC;
        impl crate::sealed::RegSpec for Intr_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt status bits."]
        pub type Intr = crate::RegValueT<Intr_SPEC>;

        impl Intr {
            #[doc = "The DSI Host Controller core has signalled an interrupt. Writing a \'1\' to this field resets the bit. Interrupt status inside the core is not affected by this."]
            #[inline(always)]
            pub fn core(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tearing Effect was signalled by a display in DBI mode. Writing a \'1\' to this field resets the bit."]
            #[inline(always)]
            pub fn dbi_te(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Command transmission error occurred in DPI mode. A command initiated by the generic slave interface was too large for transmission during the blanking period of the video timing. Writing a \'1\' to this field resets the bit."]
            #[inline(always)]
            pub fn dpi_halt(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrSet_SPEC;
        impl crate::sealed::RegSpec for IntrSet_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt set bits."]
        pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

        impl IntrSet {
            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn core_set(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn dbi_te_set(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn dpi_halt_set(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrMask_SPEC;
        impl crate::sealed::RegSpec for IntrMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt mask bits."]
        pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

        impl IntrMask {
            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn core_mask(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn dbi_te_mask(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR register."]
            #[inline(always)]
            pub fn dpi_halt_mask(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct IntrMasked_SPEC;
        impl crate::sealed::RegSpec for IntrMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt masked bits."]
        pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

        impl IntrMasked {
            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn core_masked(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn dbi_te_masked(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
            #[inline(always)]
            pub fn dpi_halt_masked(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
        pub struct DpiCmd_SPEC;
        impl crate::sealed::RegSpec for DpiCmd_SPEC {
            type DataType = u32;
        }

        #[doc = "DPI command control."]
        pub type DpiCmd = crate::RegValueT<DpiCmd_SPEC>;

        impl DpiCmd {
            #[doc = "Turns on/off the shutdown mode of a MIPI-DSI display in DPI mode. The bit is sampled with the next vertical synchronization pulse, so the video timing of the Display Controller must be active for at least one more frame. Polarity depends on the Host Controller configuration."]
            #[inline(always)]
            pub fn dpi_shutdown(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DpiCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DpiCmd_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Turns on/off the color reduction mode of a MIPI-DSI display in DPI mode. The bit is sampled with the next vertical synchronization pulse, so the video timing of the Display Controller must be active for at least one more frame. Polarity depends on the Host Controller configuration."]
            #[inline(always)]
            pub fn dpi_colormode(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, DpiCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,DpiCmd_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DpiCmd {
            #[inline(always)]
            fn default() -> DpiCmd {
                <crate::RegValueT<DpiCmd_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DbiCmd_SPEC;
        impl crate::sealed::RegSpec for DbiCmd_SPEC {
            type DataType = u32;
        }

        #[doc = "DBI command control."]
        pub type DbiCmd = crate::RegValueT<DbiCmd_SPEC>;

        impl DbiCmd {
            #[doc = "Turns on/off the reset signal for a MIPI-DSI display in DBI mode (low active). The value must only be changed while no DBI command transmission is on-going."]
            #[inline(always)]
            pub fn dbi_reset(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DbiCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DbiCmd_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DbiCmd {
            #[inline(always)]
            fn default() -> DbiCmd {
                <crate::RegValueT<DbiCmd_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyFreqRange_SPEC;
        impl crate::sealed::RegSpec for PhyFreqRange_SPEC {
            type DataType = u32;
        }

        #[doc = "PHY frequency range selection."]
        pub type PhyFreqRange = crate::RegValueT<PhyFreqRange_SPEC>;

        impl PhyFreqRange {
            #[doc = "System clock frequency configuration preset. Should be set\naccording to the following equation:\ncfgclkfreqrange\\[7:0\\] = round\\[(Fcfg_clk(MHz)-17)*4\\]."]
            #[inline(always)]
            pub fn cfg_clk_freq_range(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                PhyFreqRange_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    PhyFreqRange_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "High-speed Frequency Range Selection.\nThis signal should be set with the D-PHY in power-down and must\nnot change during operation.\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn hs_freq_range(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x7f,
                1,
                0,
                u8,
                u8,
                PhyFreqRange_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    PhyFreqRange_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyFreqRange {
            #[inline(always)]
            fn default() -> PhyFreqRange {
                <crate::RegValueT<PhyFreqRange_SPEC> as RegisterValue<_>>::new(76)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Bist_SPEC;
        impl crate::sealed::RegSpec for Bist_SPEC {
            type DataType = u32;
        }

        #[doc = "BIST control."]
        pub type Bist = crate::RegValueT<Bist_SPEC>;

        impl Bist {
            #[doc = "Start/stop for the BIST operation. Assert value \'1\' to start."]
            #[inline(always)]
            pub fn on(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Bist_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Bist_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Indicates running status. Value \'1\' Indicates BIST operation is completed."]
            #[inline(always)]
            pub fn done(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Bist_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,Bist_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the result status. \'1\' indicates BIST is successful and \'0\' indicates failure."]
            #[inline(always)]
            pub fn ok(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Bist_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,Bist_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Bist {
            #[inline(always)]
            fn default() -> Bist {
                <crate::RegValueT<Bist_SPEC> as RegisterValue<_>>::new(4)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IoContinuityTest_SPEC;
        impl crate::sealed::RegSpec for IoContinuityTest_SPEC {
            type DataType = u32;
        }

        #[doc = "IO continuity test control."]
        pub type IoContinuityTest = crate::RegValueT<IoContinuityTest_SPEC>;

        impl IoContinuityTest {
            #[doc = "Start/stop for IO continuity test. Assert value \'1\' to start."]
            #[inline(always)]
            pub fn en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IoContinuityTest_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IoContinuityTest_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Data to observe"]
            #[inline(always)]
            pub fn data(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7f,
                1,
                0,
                u8,
                u8,
                IoContinuityTest_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    IoContinuityTest_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IoContinuityTest {
            #[inline(always)]
            fn default() -> IoContinuityTest {
                <crate::RegValueT<IoContinuityTest_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PllTestConfig1_SPEC;
        impl crate::sealed::RegSpec for PllTestConfig1_SPEC {
            type DataType = u32;
        }

        #[doc = "PLL-SoC interface configuration for Test."]
        pub type PllTestConfig1 = crate::RegValueT<PllTestConfig1_SPEC>;

        impl PllTestConfig1 {
            #[doc = "VCO Internal Capacitance Control\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn vco_cntrl(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                PllTestConfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Proportional Charge Pump control\nThis signal can be overridden through D-PHY test control registers"]
            #[inline(always)]
            pub fn prop_cntrl(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3f,
                1,
                0,
                u8,
                u8,
                PllTestConfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Integral charge pump current control\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn int_cntrl(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3f,
                1,
                0,
                u8,
                u8,
                PllTestConfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Control of the effective loop-filter resistance\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn gmp_cntrl(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                PllTestConfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Charge pump bias control\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn cpbias_cntrl(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x7f,
                1,
                0,
                u8,
                u8,
                PllTestConfig1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PllTestConfig1 {
            #[inline(always)]
            fn default() -> PllTestConfig1 {
                <crate::RegValueT<PllTestConfig1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PllTestConfig2_SPEC;
        impl crate::sealed::RegSpec for PllTestConfig2_SPEC {
            type DataType = u32;
        }

        #[doc = "PLL-SoC interface configuration for Test."]
        pub type PllTestConfig2 = crate::RegValueT<PllTestConfig2_SPEC>;

        impl PllTestConfig2 {
            #[doc = "Enable signal for clkout_gp clock"]
            #[inline(always)]
            pub fn gp_clk_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Lock State Signaling.\n0: PLL is not locked\n1: PLL is locked"]
            #[inline(always)]
            pub fn lock_pll(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, PllTestConfig2_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,PllTestConfig2_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Control of the Input Frequency Division Ratio N\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn pll_n(
                self,
            ) -> crate::common::RegisterField<
                2,
                0xf,
                1,
                0,
                u8,
                u8,
                PllTestConfig2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Control of the Feedback Multiplication Ratio M\nThis signal can be overridden through D-PHY test control registers."]
            #[inline(always)]
            pub fn pll_m(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PllTestConfig2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    PllTestConfig2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Control of PLL clock output selection.\n00 - Clocks stopped\n01 - Clock generation\n10 - Buffered clkext\n11 - Forbidden"]
            #[inline(always)]
            pub fn clksel(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                PllTestConfig2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestConfig2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Control for PLL operation frequency updated.\nWhen exercised, PLL SoC control signals are latched to PLL\nshadow_registers to set PLL operating frequency."]
            #[inline(always)]
            pub fn updatepll(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force lock bit:\n0 - according to lock detector-default\n1 - lock indication forced"]
            #[inline(always)]
            pub fn force_lock(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Selection of PLL configuration mechanism. PLL can be configured\nthrough D-PHY or through SoC control and shadow control registers:\n0: SoC control and shadow registers\n1: D-PHY test control register"]
            #[inline(always)]
            pub fn pll_shadow_control(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Set to \'1\' to clear shadow registers."]
            #[inline(always)]
            pub fn shadow_clear(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<21,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop clock signal for scan dump support."]
            #[inline(always)]
            pub fn test_stop_clk_en(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<22,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Wakeuppll signal should be set to 1\'b1 during entire operation except\nwhen used as part of a relock procedure.\nThis signal has override capability over the PLL boot FSM and allows\nto trigger a new relock sequence in the system. It is set to 1\'b1 during\nnormal operation and pulsed low during at least 1uS during relock\nsequence (to trigger a new PLL relock)."]
            #[inline(always)]
            pub fn wakeuppll(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, PllTestConfig2_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<23,1,0,PllTestConfig2_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for PllTestConfig2 {
            #[inline(always)]
            fn default() -> PllTestConfig2 {
                <crate::RegValueT<PllTestConfig2_SPEC> as RegisterValue<_>>::new(11599872)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PllTestObs1_SPEC;
        impl crate::sealed::RegSpec for PllTestObs1_SPEC {
            type DataType = u32;
        }

        #[doc = "PLL Test Observation bits."]
        pub type PllTestObs1 = crate::RegValueT<PllTestObs1_SPEC>;

        impl PllTestObs1 {
            #[doc = "Output of multiplexer controlled by pll_shadow_control signal.\nThis output signal represents the control signal provided by PHY test control registers or SoC control depending on pll_shadow_control selection. Used for SOC observability of the vco_cntrl_obs that is controlling the PLL"]
            #[inline(always)]
            pub fn vco_cntrl_obs(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                PllTestObs1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestObs1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Used for SOC observability of the prop_cntrl_obs that is controlling the PLL."]
            #[inline(always)]
            pub fn prop_cntrl_obs(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3f,
                1,
                0,
                u8,
                u8,
                PllTestObs1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestObs1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Used for SOC observability of the int_cntrl_obs that is controlling the PLL."]
            #[inline(always)]
            pub fn int_cntrl_obs(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3f,
                1,
                0,
                u8,
                u8,
                PllTestObs1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestObs1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Used for SOC observability of the gmp_cntrl_obs that is\ncontrolling the PLL."]
            #[inline(always)]
            pub fn gmp_cntrl_obs(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                PllTestObs1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestObs1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Used for SOC observability of the cpbias_cntrl_obs that is\ncontrolling the PLL."]
            #[inline(always)]
            pub fn cpbias_cntrl_obs(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x7f,
                1,
                0,
                u8,
                u8,
                PllTestObs1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    20,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestObs1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PllTestObs1 {
            #[inline(always)]
            fn default() -> PllTestObs1 {
                <crate::RegValueT<PllTestObs1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PllTestObs2_SPEC;
        impl crate::sealed::RegSpec for PllTestObs2_SPEC {
            type DataType = u32;
        }

        #[doc = "PLL Test Observation bits."]
        pub type PllTestObs2 = crate::RegValueT<PllTestObs2_SPEC>;

        impl PllTestObs2 {
            #[doc = "Output of multiplexer controlled by pll_shadow_control signal.\nThis output signal represents the control signal provided by PHY test control registers or SoC control depending on pll_shadow_control selection. Used for SOC observability of the n_obs that is controlling the PLL."]
            #[inline(always)]
            pub fn pll_n_obs(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                PllTestObs2_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    PllTestObs2_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Used for SOC observability of the m_obs that is controlling the PLL."]
            #[inline(always)]
            pub fn pll_m_obs(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PllTestObs2_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    PllTestObs2_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Used for SOC observability of the pll_shadow_control_obs that is controlling the PLL"]
            #[inline(always)]
            pub fn pll_shadow_control_obs(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, PllTestObs2_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,PllTestObs2_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for PllTestObs2 {
            #[inline(always)]
            fn default() -> PllTestObs2 {
                <crate::RegValueT<PllTestObs2_SPEC> as RegisterValue<_>>::new(16384)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LpInternalLoopbackTest_SPEC;
        impl crate::sealed::RegSpec for LpInternalLoopbackTest_SPEC {
            type DataType = u32;
        }

        #[doc = "Low Power internal Loopback Test"]
        pub type LpInternalLoopbackTest = crate::RegValueT<LpInternalLoopbackTest_SPEC>;

        impl LpInternalLoopbackTest {
            #[doc = "Indicate that rxdatasec field is valid. SW can poll this bit before reading the rxdatasec field"]
            #[inline(always)]
            pub fn rxdataesc_valid(
                self,
            ) -> crate::common::RegisterFieldBool<
                0,
                1,
                0,
                LpInternalLoopbackTest_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterFieldBool::<
                    0,
                    1,
                    0,
                    LpInternalLoopbackTest_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Received low power internal loopback data on rxdataesc. The SW can configure the Generic interface to send short packet with payload size of 2 bytes and the first byte sent would appear on this field, if received successfully."]
            #[inline(always)]
            pub fn rxdataesc(
                self,
            ) -> crate::common::RegisterField<
                1,
                0xff,
                1,
                0,
                u8,
                u8,
                LpInternalLoopbackTest_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    LpInternalLoopbackTest_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Received low power internal loopback data on rxtriggeresc. The TX data can be sent by writing to PHY_TX_TRIGGERS register (one hot encoded)"]
            #[inline(always)]
            pub fn rxtriggeresc(
                self,
            ) -> crate::common::RegisterField<
                9,
                0xf,
                1,
                0,
                u8,
                u8,
                LpInternalLoopbackTest_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    9,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    LpInternalLoopbackTest_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LpInternalLoopbackTest {
            #[inline(always)]
            fn default() -> LpInternalLoopbackTest {
                <crate::RegValueT<LpInternalLoopbackTest_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "DSI Registers"]
    #[non_exhaustive]
    pub struct _GfxssMipidsiDwcmipidsi;

    #[doc = "DSI Registers"]
    pub type GfxssMipidsiDwcmipidsi = &'static _GfxssMipidsiDwcmipidsi;

    unsafe impl ::core::marker::Sync for _GfxssMipidsiDwcmipidsi {}
    impl _GfxssMipidsiDwcmipidsi {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Contains the version of the DSI host controller."]
        #[inline(always)]
        pub const fn version(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::Version_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::Version_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(0usize))
            }
        }

        #[doc = "Controls the power up of the controller."]
        #[inline(always)]
        pub const fn pwr_up(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PwrUp_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PwrUp_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(4usize))
            }
        }

        #[doc = "Configures the factor for internal dividers to divide lanebyteclk for timeout purposes."]
        #[inline(always)]
        pub const fn clkmgr_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::ClkmgrCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::ClkmgrCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(8usize))
            }
        }

        #[doc = "Configures the Virtual Channel ID for DPI traffic."]
        #[inline(always)]
        pub const fn dpi_vcid(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::DpiVcid_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DpiVcid_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(12usize))
            }
        }

        #[doc = "Configures DPI color coding."]
        #[inline(always)]
        pub const fn dpi_color_coding(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::DpiColorCoding_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DpiColorCoding_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(16usize))
            }
        }

        #[doc = "Configures the polarity of DPI signals."]
        #[inline(always)]
        pub const fn dpi_cfg_pol(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::DpiCfgPol_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DpiCfgPol_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(20usize))
            }
        }

        #[doc = "Configures the timing for low-power commands sent while in video mode."]
        #[inline(always)]
        pub const fn dpi_lp_cmd_tim(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::DpiLpCmdTim_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DpiLpCmdTim_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(24usize))
            }
        }

        #[doc = "Configures Virtual Channel ID for DBI traffic."]
        #[inline(always)]
        pub const fn dbi_vcid(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::DbiVcid_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DbiVcid_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(28usize))
            }
        }

        #[doc = "Configures the bit width of pixels for DBI."]
        #[inline(always)]
        pub const fn dbi_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::DbiCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DbiCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(32usize))
            }
        }

        #[doc = "Configures whether DWC_mipi_dsi_host is to partition DBI traffic automatically."]
        #[inline(always)]
        pub const fn dbi_partitioning_en(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::DbiPartitioningEn_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_mipidsi_dwcmipidsi::DbiPartitioningEn_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(36usize))
            }
        }

        #[doc = "Configures the command size and the size for automatic partitioning of DBI packets."]
        #[inline(always)]
        pub const fn dbi_cmdsize(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::DbiCmdsize_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DbiCmdsize_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(40usize))
            }
        }

        #[doc = "Configures how EoTp, BTA, CRC and ECC are to be used, to meet peripherals characteristics"]
        #[inline(always)]
        pub const fn pckhdl_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PckhdlCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PckhdlCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(44usize))
            }
        }

        #[doc = "Configures the Virtual Channel ID of READ responses to store and return to Generic interface."]
        #[inline(always)]
        pub const fn gen_vcid(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::GenVcid_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::GenVcid_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(48usize))
            }
        }

        #[doc = "Configures the mode of operation between Video or Command Mode. (Commands can still be sent while in video mode.)"]
        #[inline(always)]
        pub const fn mode_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::ModeCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::ModeCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(52usize))
            }
        }

        #[doc = "Configures several aspects of Video mode operation, the transmission mode, switching to low-power in the middle of a frame, enabling acknowledge and whether to send commands in low-power."]
        #[inline(always)]
        pub const fn vid_mode_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::VidModeCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidModeCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(56usize))
            }
        }

        #[doc = "Configures the video packet size."]
        #[inline(always)]
        pub const fn vid_pkt_size(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::VidPktSize_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidPktSize_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(60usize))
            }
        }

        #[doc = "Configures the number of chunks to use. The data in each chunk has the size provided by VID_PKT_SIZE."]
        #[inline(always)]
        pub const fn vid_num_chunks(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidNumChunks_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidNumChunks_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(64usize))
            }
        }

        #[doc = "Configures the size of null packets."]
        #[inline(always)]
        pub const fn vid_null_size(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidNullSize_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidNullSize_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(68usize))
            }
        }

        #[doc = "Configures the video HSA time."]
        #[inline(always)]
        pub const fn vid_hsa_time(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::VidHsaTime_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidHsaTime_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(72usize))
            }
        }

        #[doc = "Configures the video HBP time."]
        #[inline(always)]
        pub const fn vid_hbp_time(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::VidHbpTime_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidHbpTime_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(76usize))
            }
        }

        #[doc = "Configures the overall time for each video line."]
        #[inline(always)]
        pub const fn vid_hline_time(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidHlineTime_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidHlineTime_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(80usize))
            }
        }

        #[doc = "Configures the VSA period."]
        #[inline(always)]
        pub const fn vid_vsa_lines(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVsaLines_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidVsaLines_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(84usize))
            }
        }

        #[doc = "Configures the VBP period."]
        #[inline(always)]
        pub const fn vid_vbp_lines(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVbpLines_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidVbpLines_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(88usize))
            }
        }

        #[doc = "Configures the VFP period."]
        #[inline(always)]
        pub const fn vid_vfp_lines(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVfpLines_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidVfpLines_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(92usize))
            }
        }

        #[doc = "Configures the vertical resolution of video."]
        #[inline(always)]
        pub const fn vid_vactive_lines(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVactiveLines_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_mipidsi_dwcmipidsi::VidVactiveLines_SPEC,
                    crate::common::RW,
                >::from_ptr(self._svd2pac_as_ptr().add(96usize))
            }
        }

        #[doc = "Configures several aspect of command mode operation, tearing effect, acknowledge for each packet and the speed mode to transmit each Data Type related to commands."]
        #[inline(always)]
        pub const fn cmd_mode_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::CmdModeCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::CmdModeCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(104usize))
            }
        }

        #[doc = "Sets the header for new packets sent using the Generic interface."]
        #[inline(always)]
        pub const fn gen_hdr(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::GenHdr_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::GenHdr_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(108usize))
            }
        }

        #[doc = "Sets the payload for packets sent using the Generic interface and, when read returns the contents of READ responses from the peripheral."]
        #[inline(always)]
        pub const fn gen_pld_data(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::GenPldData_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::GenPldData_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(112usize))
            }
        }

        #[doc = "Contains information about the status of FIFOs related to DBI and Generic interface."]
        #[inline(always)]
        pub const fn cmd_pkt_status(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::CmdPktStatus_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::CmdPktStatus_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(116usize))
            }
        }

        #[doc = "Configures counters that trigger timeout errors. These are used to warn the system of a failure, through an interrupt, and restart the controller in case of unexpected situations that cause deadlock conditions."]
        #[inline(always)]
        pub const fn to_cnt_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::ToCntCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::ToCntCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(120usize))
            }
        }

        #[doc = "Configures the Peripheral Response timeout after high-speed Read operations."]
        #[inline(always)]
        pub const fn hs_rd_to_cnt(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::HsRdToCnt_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::HsRdToCnt_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(124usize))
            }
        }

        #[doc = "Configures the Peripheral Response timeout after low-power Read operations."]
        #[inline(always)]
        pub const fn lp_rd_to_cnt(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::LpRdToCnt_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::LpRdToCnt_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(128usize))
            }
        }

        #[doc = "Configures the Peripheral Response timeout after high-speed Write operations."]
        #[inline(always)]
        pub const fn hs_wr_to_cnt(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::HsWrToCnt_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::HsWrToCnt_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(132usize))
            }
        }

        #[doc = "Configures the Peripheral Response timeout after low-power Write operations."]
        #[inline(always)]
        pub const fn lp_wr_to_cnt(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::LpWrToCnt_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::LpWrToCnt_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(136usize))
            }
        }

        #[doc = "Configures the Peripheral Response timeout after Bus Turnaround completion."]
        #[inline(always)]
        pub const fn bta_to_cnt(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::BtaToCnt_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::BtaToCnt_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(140usize))
            }
        }

        #[doc = "Stores 3D control information for VSS packets in video mode."]
        #[inline(always)]
        pub const fn sdf_3d(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::Sdf3D_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::Sdf3D_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(144usize))
            }
        }

        #[doc = "Configures the possibility for using non continuous clock in the clock lane."]
        #[inline(always)]
        pub const fn lpclk_ctrl(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::LpclkCtrl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::LpclkCtrl_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(148usize))
            }
        }

        #[doc = "Sets the time that DWC_mipi_dsi_host assumes in calculations for the clock lane to switch between high-speed and low-power."]
        #[inline(always)]
        pub const fn phy_tmr_lpclk_cfg(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::PhyTmrLpclkCfg_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyTmrLpclkCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(152usize))
            }
        }

        #[doc = "Sets the time that DWC_mipi_dsi_host assumes in calculations for the data lanes to switch between high-speed and low-power."]
        #[inline(always)]
        pub const fn phy_tmr_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PhyTmrCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyTmrCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(156usize))
            }
        }

        #[doc = "Controls resets and the PLL of the D-PHY."]
        #[inline(always)]
        pub const fn phy_rstz(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PhyRstz_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyRstz_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(160usize))
            }
        }

        #[doc = "Configures the number of active lanes and the minimum time to remain in stop state."]
        #[inline(always)]
        pub const fn phy_if_cfg(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PhyIfCfg_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyIfCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(164usize))
            }
        }

        #[doc = "Configures entering and leaving ULPS in the D-PHY."]
        #[inline(always)]
        pub const fn phy_ulps_ctrl(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::PhyUlpsCtrl_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyUlpsCtrl_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(168usize))
            }
        }

        #[doc = "Configures the pins that activate triggers in the D-PHY."]
        #[inline(always)]
        pub const fn phy_tx_triggers(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::PhyTxTriggers_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyTxTriggers_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(172usize))
            }
        }

        #[doc = "Contains information about the status of the D-PHY."]
        #[inline(always)]
        pub const fn phy_status(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PhyStatus_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyStatus_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(176usize))
            }
        }

        #[doc = "Controls clock and clear pins of the D-PHY vendor specific interface."]
        #[inline(always)]
        pub const fn phy_tst_ctrl0(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::PhyTstCtrl0_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyTstCtrl0_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(180usize))
            }
        }

        #[doc = "Controls data and enable pins of the D-PHY vendor specific interface."]
        #[inline(always)]
        pub const fn phy_tst_ctrl1(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::PhyTstCtrl1_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyTstCtrl1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(184usize))
            }
        }

        #[doc = "Contains the status of interrupt sources from acknowledge reports and the D-PHY."]
        #[inline(always)]
        pub const fn int_st0(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::IntSt0_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::IntSt0_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(188usize))
            }
        }

        #[doc = "Contains the status of interrupt sources related to timeouts, ECC, CRC, packet size, EoTp, Generic and DBI interfaces."]
        #[inline(always)]
        pub const fn int_st1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::IntSt1_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::IntSt1_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(192usize))
            }
        }

        #[doc = "Configures masks for the sources of interrupts that affect the INT_ST0 register. Write 1 to un-mask each error report."]
        #[inline(always)]
        pub const fn int_msk0(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::IntMsk0_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::IntMsk0_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(196usize))
            }
        }

        #[doc = "Configures masks for the sources of interrupts that affect the INT_ST1 register."]
        #[inline(always)]
        pub const fn int_msk1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::IntMsk1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::IntMsk1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(200usize))
            }
        }

        #[doc = "Controls the skew calibration of D-PHY."]
        #[inline(always)]
        pub const fn phy_cal(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::PhyCal_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyCal_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(204usize))
            }
        }

        #[doc = "Forces interrupt that affect the INT_ST0 register."]
        #[inline(always)]
        pub const fn int_force0(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::IntForce0_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::IntForce0_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(216usize))
            }
        }

        #[doc = "Forces interrupts that affect the INT_ST1 register."]
        #[inline(always)]
        pub const fn int_force1(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::IntForce1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::IntForce1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(220usize))
            }
        }

        #[doc = "Configures Display Stream Compression."]
        #[inline(always)]
        pub const fn dsc_parameter(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::DscParameter_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DscParameter_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(240usize))
            }
        }

        #[doc = "Configures times related to PHY to perform some operations in lane byte clock cycles."]
        #[inline(always)]
        pub const fn phy_tmr_rd_cfg(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::PhyTmrRdCfg_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::PhyTmrRdCfg_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(244usize))
            }
        }

        #[doc = "Controls dpi shadow feature"]
        #[inline(always)]
        pub const fn vid_shadow_ctrl(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidShadowCtrl_SPEC,
            crate::common::RW,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidShadowCtrl_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(256usize))
            }
        }

        #[doc = "Holds the value that controller is using for DPI_VCID."]
        #[inline(always)]
        pub const fn dpi_vcid_act(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::DpiVcidAct_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DpiVcidAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(268usize))
            }
        }

        #[doc = "Holds the value that controller is using for DPI_COLOR_CODING."]
        #[inline(always)]
        pub const fn dpi_color_coding_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::DpiColorCodingAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_mipidsi_dwcmipidsi::DpiColorCodingAct_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(272usize))
            }
        }

        #[doc = "Holds the value that controller is using for DPI_LP_CMD_TIM."]
        #[inline(always)]
        pub const fn dpi_lp_cmd_tim_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::DpiLpCmdTimAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::DpiLpCmdTimAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(280usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_MODE_CFG."]
        #[inline(always)]
        pub const fn vid_mode_cfg_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidModeCfgAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidModeCfgAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(312usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_PKT_SIZE."]
        #[inline(always)]
        pub const fn vid_pkt_size_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidPktSizeAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidPktSizeAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(316usize))
            }
        }

        #[doc = "This register holds the value that controller is using for VID_NUM_CHUNKS."]
        #[inline(always)]
        pub const fn vid_num_chunks_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidNumChunksAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidNumChunksAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(320usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_NULL_SIZE."]
        #[inline(always)]
        pub const fn vid_null_size_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidNullSizeAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidNullSizeAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(324usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_HSA_TIME."]
        #[inline(always)]
        pub const fn vid_hsa_time_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidHsaTimeAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidHsaTimeAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(328usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_HBP_TIME."]
        #[inline(always)]
        pub const fn vid_hbp_time_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidHbpTimeAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidHbpTimeAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(332usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_HLINE_TIME."]
        #[inline(always)]
        pub const fn vid_hline_time_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidHlineTimeAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidHlineTimeAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(336usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_VSA_LINES."]
        #[inline(always)]
        pub const fn vid_vsa_lines_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVsaLinesAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidVsaLinesAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(340usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_VBP_LINES."]
        #[inline(always)]
        pub const fn vid_vbp_lines_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVbpLinesAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidVbpLinesAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(344usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_VFP_LINES."]
        #[inline(always)]
        pub const fn vid_vfp_lines_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVfpLinesAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidVfpLinesAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(348usize))
            }
        }

        #[doc = "Holds the value that controller is using for VID_VACTIVE_LINES."]
        #[inline(always)]
        pub const fn vid_vactive_lines_act(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidVactiveLinesAct_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<
                    gfxss_mipidsi_dwcmipidsi::VidVactiveLinesAct_SPEC,
                    crate::common::R,
                >::from_ptr(self._svd2pac_as_ptr().add(352usize))
            }
        }

        #[doc = "Contains information about the status of FIFOs related to DPI and eDPI interfaces."]
        #[inline(always)]
        pub const fn vid_pkt_status(
            &self,
        ) -> &'static crate::common::Reg<
            gfxss_mipidsi_dwcmipidsi::VidPktStatus_SPEC,
            crate::common::R,
        > {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::VidPktStatus_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(360usize))
            }
        }

        #[doc = "Holds the value that controller is using for SDF_3D."]
        #[inline(always)]
        pub const fn sdf_3d_act(
            &self,
        ) -> &'static crate::common::Reg<gfxss_mipidsi_dwcmipidsi::Sdf3DAct_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<gfxss_mipidsi_dwcmipidsi::Sdf3DAct_SPEC, crate::common::R>::from_ptr(self._svd2pac_as_ptr().add(400usize))
            }
        }
    }

    unsafe impl AsPtr for _GfxssMipidsiDwcmipidsi {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod gfxss_mipidsi_dwcmipidsi {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Version_SPEC;
        impl crate::sealed::RegSpec for Version_SPEC {
            type DataType = u32;
        }

        #[doc = "Contains the version of the DSI host controller."]
        pub type Version = crate::RegValueT<Version_SPEC>;

        impl Version {
            #[doc = "This field indicates the version of the DWC_mipi_dsi_host."]
            #[inline(always)]
            pub fn version_version(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Version_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Version_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Version {
            #[inline(always)]
            fn default() -> Version {
                <crate::RegValueT<Version_SPEC> as RegisterValue<_>>::new(808531249)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PwrUp_SPEC;
        impl crate::sealed::RegSpec for PwrUp_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls the power up of the controller."]
        pub type PwrUp = crate::RegValueT<PwrUp_SPEC>;

        impl PwrUp {
            #[doc = "This bit configures the controller either to power up or to reset."]
            #[inline(always)]
            pub fn pwr_up_shutdownz(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                pwr_up::PwrUpShutdownz,
                pwr_up::PwrUpShutdownz,
                PwrUp_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    pwr_up::PwrUpShutdownz,
                    pwr_up::PwrUpShutdownz,
                    PwrUp_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn pwr_up_rsvd_31_1(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7fffffff,
                1,
                0,
                u32,
                u32,
                PwrUp_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PwrUp_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PwrUp {
            #[inline(always)]
            fn default() -> PwrUp {
                <crate::RegValueT<PwrUp_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod pwr_up {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct PwrUpShutdownz_SPEC;
            pub type PwrUpShutdownz = crate::EnumBitfieldStruct<u8, PwrUpShutdownz_SPEC>;
            impl PwrUpShutdownz {
                #[doc = "(none)"]
                pub const POWERUP: Self = Self::new(1);

                #[doc = "(none)"]
                pub const RESET: Self = Self::new(0);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ClkmgrCfg_SPEC;
        impl crate::sealed::RegSpec for ClkmgrCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the factor for internal dividers to divide lanebyteclk for timeout purposes."]
        pub type ClkmgrCfg = crate::RegValueT<ClkmgrCfg_SPEC>;

        impl ClkmgrCfg {
            #[doc = "This field indicates the division factor for the TX Escape clock source (lanebyteclk). The values 0 and 1 stop the TX_ESC clock generation."]
            #[inline(always)]
            pub fn clkmgr_cfg_tx_esc_clk_division(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ClkmgrCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    ClkmgrCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates the division factor for the Time Out clock used as the timing unit in the configuration of high-speed to low-power and low-power to high-speed transition error."]
            #[inline(always)]
            pub fn clkmgr_cfg_to_clk_division(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                ClkmgrCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    ClkmgrCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn clkmgr_cfg_rsvd_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                ClkmgrCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    ClkmgrCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ClkmgrCfg {
            #[inline(always)]
            fn default() -> ClkmgrCfg {
                <crate::RegValueT<ClkmgrCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiVcid_SPEC;
        impl crate::sealed::RegSpec for DpiVcid_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Virtual Channel ID for DPI traffic."]
        pub type DpiVcid = crate::RegValueT<DpiVcid_SPEC>;

        impl DpiVcid {
            #[doc = "This field configures the DPI virtual channel id that is indexed to the Video mode packets."]
            #[inline(always)]
            pub fn dpi_vcid_dpi_vcid(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DpiVcid_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,DpiVcid_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_vcid_rsvd_31_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                DpiVcid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    DpiVcid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiVcid {
            #[inline(always)]
            fn default() -> DpiVcid {
                <crate::RegValueT<DpiVcid_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiColorCoding_SPEC;
        impl crate::sealed::RegSpec for DpiColorCoding_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures DPI color coding."]
        pub type DpiColorCoding = crate::RegValueT<DpiColorCoding_SPEC>;

        impl DpiColorCoding {
            #[doc = "This field configures the DPI color for Video Mode/eDPI Command Mode coding as follows:"]
            #[inline(always)]
            pub fn dpi_color_coding_dpi_color_coding(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                dpi_color_coding::DpiColorCodingDpiColorCoding,
                dpi_color_coding::DpiColorCodingDpiColorCoding,
                DpiColorCoding_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    dpi_color_coding::DpiColorCodingDpiColorCoding,
                    dpi_color_coding::DpiColorCodingDpiColorCoding,
                    DpiColorCoding_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_color_coding_rsvd_7_4(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                DpiColorCoding_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    DpiColorCoding_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When set to 1, this bit activates loosely packed variant to 18-bit configurations."]
            #[inline(always)]
            pub fn dpi_color_coding_loosely18_en(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, DpiColorCoding_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,DpiColorCoding_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_color_coding_rsvd_31_9(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x7fffff,
                1,
                0,
                u32,
                u32,
                DpiColorCoding_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    9,
                    0x7fffff,
                    1,
                    0,
                    u32,
                    u32,
                    DpiColorCoding_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiColorCoding {
            #[inline(always)]
            fn default() -> DpiColorCoding {
                <crate::RegValueT<DpiColorCoding_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod dpi_color_coding {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DpiColorCodingDpiColorCoding_SPEC;
            pub type DpiColorCodingDpiColorCoding =
                crate::EnumBitfieldStruct<u8, DpiColorCodingDpiColorCoding_SPEC>;
            impl DpiColorCodingDpiColorCoding {
                #[doc = "(none)"]
                pub const CC_00: Self = Self::new(0);

                #[doc = "(none)"]
                pub const CC_01: Self = Self::new(1);

                #[doc = "(none)"]
                pub const CC_02: Self = Self::new(2);

                #[doc = "(none)"]
                pub const CC_03: Self = Self::new(3);

                #[doc = "(none)"]
                pub const CC_04: Self = Self::new(4);

                #[doc = "(none)"]
                pub const CC_05: Self = Self::new(5);

                #[doc = "(none)"]
                pub const CC_06: Self = Self::new(6);

                #[doc = "(none)"]
                pub const CC_07: Self = Self::new(7);

                #[doc = "(none)"]
                pub const CC_08: Self = Self::new(8);

                #[doc = "(none)"]
                pub const CC_09: Self = Self::new(9);

                #[doc = "(none)"]
                pub const CC_10: Self = Self::new(10);

                #[doc = "(none)"]
                pub const CC_11: Self = Self::new(11);

                #[doc = "(none)"]
                pub const CC_12: Self = Self::new(12);

                #[doc = "(none)"]
                pub const CC_13: Self = Self::new(13);

                #[doc = "(none)"]
                pub const CC_14: Self = Self::new(14);

                #[doc = "(none)"]
                pub const CC_15: Self = Self::new(15);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiCfgPol_SPEC;
        impl crate::sealed::RegSpec for DpiCfgPol_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the polarity of DPI signals."]
        pub type DpiCfgPol = crate::RegValueT<DpiCfgPol_SPEC>;

        impl DpiCfgPol {
            #[doc = "When set to 1, this bit configures the data enable pin (dpidataen) as active low."]
            #[inline(always)]
            pub fn dpi_cfg_pol_dataen_active_low(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DpiCfgPol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DpiCfgPol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit configures the vertical synchronism pin (dpivsync) as active low."]
            #[inline(always)]
            pub fn dpi_cfg_pol_vsync_active_low(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, DpiCfgPol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,DpiCfgPol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit configures the horizontal synchronism pin (dpihsync) as active low."]
            #[inline(always)]
            pub fn dpi_cfg_pol_hsync_active_low(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, DpiCfgPol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,DpiCfgPol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit configures the shutdown pin (dpishutdn) as active low."]
            #[inline(always)]
            pub fn dpi_cfg_pol_shutd_active_low(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, DpiCfgPol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,DpiCfgPol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit configures the color mode pin (dpicolorm) as active low."]
            #[inline(always)]
            pub fn dpi_cfg_pol_colorm_active_low(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, DpiCfgPol_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,DpiCfgPol_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_cfg_pol_rsvd_31_5(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x7ffffff,
                1,
                0,
                u32,
                u32,
                DpiCfgPol_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    5,
                    0x7ffffff,
                    1,
                    0,
                    u32,
                    u32,
                    DpiCfgPol_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiCfgPol {
            #[inline(always)]
            fn default() -> DpiCfgPol {
                <crate::RegValueT<DpiCfgPol_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiLpCmdTim_SPEC;
        impl crate::sealed::RegSpec for DpiLpCmdTim_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the timing for low-power commands sent while in video mode."]
        pub type DpiLpCmdTim = crate::RegValueT<DpiLpCmdTim_SPEC>;

        impl DpiLpCmdTim {
            #[doc = "This field is used for the transmission of commands in low-power mode. It defines the size, in bytes, of the largest packet that can fit in a line during the VACT region."]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_invact_lpcmd_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTim_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTim_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_rsvd_15_8(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTim_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTim_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field is used for the transmission of commands in low-power mode. It defines the size, in bytes, of the largest packet that can fit in a line during the VSA, VBP, and VFP regions."]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_outvact_lpcmd_time(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTim_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTim_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_rsvd_31_24(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTim_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTim_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiLpCmdTim {
            #[inline(always)]
            fn default() -> DpiLpCmdTim {
                <crate::RegValueT<DpiLpCmdTim_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DbiVcid_SPEC;
        impl crate::sealed::RegSpec for DbiVcid_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures Virtual Channel ID for DBI traffic."]
        pub type DbiVcid = crate::RegValueT<DbiVcid_SPEC>;

        impl DbiVcid {
            #[doc = "This field configures the virtual channel id that is indexed to the DCS packets from DBI."]
            #[inline(always)]
            pub fn dbi_vcid_dbi_vcid(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DbiVcid_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,DbiVcid_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dbi_vcid_rsvd_31_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                DbiVcid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    DbiVcid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DbiVcid {
            #[inline(always)]
            fn default() -> DbiVcid {
                <crate::RegValueT<DbiVcid_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DbiCfg_SPEC;
        impl crate::sealed::RegSpec for DbiCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the bit width of pixels for DBI."]
        pub type DbiCfg = crate::RegValueT<DbiCfg_SPEC>;

        impl DbiCfg {
            #[doc = "This field configures the DBI input pixel data as follows:"]
            #[inline(always)]
            pub fn dbi_cfg_in_dbi_conf(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                dbi_cfg::DbiCfgInDbiConf,
                dbi_cfg::DbiCfgInDbiConf,
                DbiCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    dbi_cfg::DbiCfgInDbiConf,
                    dbi_cfg::DbiCfgInDbiConf,
                    DbiCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dbi_cfg_rsvd_7_4(
                self,
            ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DbiCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<4,0xf,1,0,u8,u8,DbiCfg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This field configures the DBI output pixel data as follows:"]
            #[inline(always)]
            pub fn dbi_cfg_out_dbi_conf(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                dbi_cfg::DbiCfgOutDbiConf,
                dbi_cfg::DbiCfgOutDbiConf,
                DbiCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    dbi_cfg::DbiCfgOutDbiConf,
                    dbi_cfg::DbiCfgOutDbiConf,
                    DbiCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dbi_cfg_rsvd_15_12(
                self,
            ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, DbiCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<12,0xf,1,0,u8,u8,DbiCfg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This field configures the size used to transport the Write Lut commands as follows:"]
            #[inline(always)]
            pub fn dbi_cfg_lut_size_conf(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                dbi_cfg::DbiCfgLutSizeConf,
                dbi_cfg::DbiCfgLutSizeConf,
                DbiCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    dbi_cfg::DbiCfgLutSizeConf,
                    dbi_cfg::DbiCfgLutSizeConf,
                    DbiCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dbi_cfg_rsvd_31_18(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3fff,
                1,
                0,
                u16,
                u16,
                DbiCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    DbiCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DbiCfg {
            #[inline(always)]
            fn default() -> DbiCfg {
                <crate::RegValueT<DbiCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod dbi_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DbiCfgInDbiConf_SPEC;
            pub type DbiCfgInDbiConf = crate::EnumBitfieldStruct<u8, DbiCfgInDbiConf_SPEC>;
            impl DbiCfgInDbiConf {
                #[doc = "(none)"]
                pub const PIXELDATA_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const PIXELDATA_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const PIXELDATA_10: Self = Self::new(10);

                #[doc = "(none)"]
                pub const PIXELDATA_11: Self = Self::new(11);

                #[doc = "(none)"]
                pub const PIXELDATA_12: Self = Self::new(12);

                #[doc = "(none)"]
                pub const PIXELDATA_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const PIXELDATA_3: Self = Self::new(3);

                #[doc = "(none)"]
                pub const PIXELDATA_4: Self = Self::new(4);

                #[doc = "(none)"]
                pub const PIXELDATA_5: Self = Self::new(5);

                #[doc = "(none)"]
                pub const PIXELDATA_6: Self = Self::new(6);

                #[doc = "(none)"]
                pub const PIXELDATA_7: Self = Self::new(7);

                #[doc = "(none)"]
                pub const PIXELDATA_8: Self = Self::new(8);

                #[doc = "(none)"]
                pub const PIXELDATA_9: Self = Self::new(9);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DbiCfgOutDbiConf_SPEC;
            pub type DbiCfgOutDbiConf = crate::EnumBitfieldStruct<u8, DbiCfgOutDbiConf_SPEC>;
            impl DbiCfgOutDbiConf {
                #[doc = "(none)"]
                pub const PIXELDATA_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const PIXELDATA_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const PIXELDATA_10: Self = Self::new(10);

                #[doc = "(none)"]
                pub const PIXELDATA_11: Self = Self::new(11);

                #[doc = "(none)"]
                pub const PIXELDATA_12: Self = Self::new(12);

                #[doc = "(none)"]
                pub const PIXELDATA_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const PIXELDATA_3: Self = Self::new(3);

                #[doc = "(none)"]
                pub const PIXELDATA_4: Self = Self::new(4);

                #[doc = "(none)"]
                pub const PIXELDATA_5: Self = Self::new(5);

                #[doc = "(none)"]
                pub const PIXELDATA_6: Self = Self::new(6);

                #[doc = "(none)"]
                pub const PIXELDATA_7: Self = Self::new(7);

                #[doc = "(none)"]
                pub const PIXELDATA_8: Self = Self::new(8);

                #[doc = "(none)"]
                pub const PIXELDATA_9: Self = Self::new(9);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DbiCfgLutSizeConf_SPEC;
            pub type DbiCfgLutSizeConf = crate::EnumBitfieldStruct<u8, DbiCfgLutSizeConf_SPEC>;
            impl DbiCfgLutSizeConf {
                #[doc = "(none)"]
                pub const LUTSIZE_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LUTSIZE_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const LUTSIZE_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const LUTSIZE_3: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DbiPartitioningEn_SPEC;
        impl crate::sealed::RegSpec for DbiPartitioningEn_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures whether DWC_mipi_dsi_host is to partition DBI traffic automatically."]
        pub type DbiPartitioningEn = crate::RegValueT<DbiPartitioningEn_SPEC>;

        impl DbiPartitioningEn {
            #[doc = "When set to 1, this bit enables the use of write_memory_continue input commands (system needs to ensure correct partitioning of Long Write commands). When not set, partitioning is automatically performed in the DWC_mipi_dsi_host."]
            #[inline(always)]
            pub fn dbi_partitioning_en_partitioning_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DbiPartitioningEn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DbiPartitioningEn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dbi_partitioning_en_rsvd_31_1(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7fffffff,
                1,
                0,
                u32,
                u32,
                DbiPartitioningEn_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    DbiPartitioningEn_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DbiPartitioningEn {
            #[inline(always)]
            fn default() -> DbiPartitioningEn {
                <crate::RegValueT<DbiPartitioningEn_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DbiCmdsize_SPEC;
        impl crate::sealed::RegSpec for DbiCmdsize_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the command size and the size for automatic partitioning of DBI packets."]
        pub type DbiCmdsize = crate::RegValueT<DbiCmdsize_SPEC>;

        impl DbiCmdsize {
            #[doc = "This field configures the size of the DCS write memory commands. The size of DSI packet payload is the actual payload size minus 1, because the DCS command is in the DSI packet payload."]
            #[inline(always)]
            pub fn dbi_cmdsize_wr_cmd_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DbiCmdsize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    DbiCmdsize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field configures the maximum allowed size for a DCS write memory command. This field is used to partition a write memory command into one write_memory_start and a variable number of write_memory_continue commands. It is only used if the partitioning_en bit of the DBI_CFG register is disabled. The size of the DSI packet payload is the actual payload size minus 1, because the DCS command is in the DSI packet payload."]
            #[inline(always)]
            pub fn dbi_cmdsize_allowed_cmd_size(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                DbiCmdsize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    DbiCmdsize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DbiCmdsize {
            #[inline(always)]
            fn default() -> DbiCmdsize {
                <crate::RegValueT<DbiCmdsize_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PckhdlCfg_SPEC;
        impl crate::sealed::RegSpec for PckhdlCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures how EoTp, BTA, CRC and ECC are to be used, to meet peripherals characteristics"]
        pub type PckhdlCfg = crate::RegValueT<PckhdlCfg_SPEC>;

        impl PckhdlCfg {
            #[doc = "When set to 1, this bit enables the EoTp transmission in high-speed."]
            #[inline(always)]
            pub fn pckhdl_cfg_eotp_tx_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PckhdlCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PckhdlCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the EoTp reception."]
            #[inline(always)]
            pub fn pckhdl_cfg_eotp_rx_en(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, PckhdlCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,PckhdlCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the Bus Turn-Around (BTA) request."]
            #[inline(always)]
            pub fn pckhdl_cfg_bta_en(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, PckhdlCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,PckhdlCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the ECC reception, error correction, and reporting."]
            #[inline(always)]
            pub fn pckhdl_cfg_ecc_rx_en(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, PckhdlCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,PckhdlCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the CRC reception and error reporting."]
            #[inline(always)]
            pub fn pckhdl_cfg_crc_rx_en(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, PckhdlCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,PckhdlCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the EoTp transmission in low-power."]
            #[inline(always)]
            pub fn pckhdl_cfg_eotp_tx_lp_en(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, PckhdlCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,PckhdlCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn pckhdl_cfg_rsvd_31_6(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                PckhdlCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3ffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PckhdlCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PckhdlCfg {
            #[inline(always)]
            fn default() -> PckhdlCfg {
                <crate::RegValueT<PckhdlCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct GenVcid_SPEC;
        impl crate::sealed::RegSpec for GenVcid_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Virtual Channel ID of READ responses to store and return to Generic interface."]
        pub type GenVcid = crate::RegValueT<GenVcid_SPEC>;

        impl GenVcid {
            #[doc = "This field indicates the Generic interface read-back virtual channel identification."]
            #[inline(always)]
            pub fn gen_vcid_gen_vcid_rx(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, GenVcid_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,GenVcid_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gen_vcid_rsvd_7_2(
                self,
            ) -> crate::common::RegisterField<2, 0x3f, 1, 0, u8, u8, GenVcid_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<2,0x3f,1,0,u8,u8,GenVcid_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This field indicates the virtual channel identification for tear effect by hardware"]
            #[inline(always)]
            pub fn gen_vcid_gen_vcid_tear_auto(
                self,
            ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, GenVcid_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x3,1,0,u8,u8,GenVcid_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gen_vcid_rsvd_15_10(
                self,
            ) -> crate::common::RegisterField<10, 0x3f, 1, 0, u8, u8, GenVcid_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<10,0x3f,1,0,u8,u8,GenVcid_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This field indicates the Generic interface virtual channel identification where generic packet is automatically generated & transmitted."]
            #[inline(always)]
            pub fn gen_vcid_gen_vcid_tx_auto(
                self,
            ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, GenVcid_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x3,1,0,u8,u8,GenVcid_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gen_vcid_rsvd_31_18(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3fff,
                1,
                0,
                u16,
                u16,
                GenVcid_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    GenVcid_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for GenVcid {
            #[inline(always)]
            fn default() -> GenVcid {
                <crate::RegValueT<GenVcid_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ModeCfg_SPEC;
        impl crate::sealed::RegSpec for ModeCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the mode of operation between Video or Command Mode. (Commands can still be sent while in video mode.)"]
        pub type ModeCfg = crate::RegValueT<ModeCfg_SPEC>;

        impl ModeCfg {
            #[doc = "This bit configures the operation mode:"]
            #[inline(always)]
            pub fn mode_cfg_cmd_video_mode(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                mode_cfg::ModeCfgCmdVideoMode,
                mode_cfg::ModeCfgCmdVideoMode,
                ModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    mode_cfg::ModeCfgCmdVideoMode,
                    mode_cfg::ModeCfgCmdVideoMode,
                    ModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mode_cfg_rsvd_31_1(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7fffffff,
                1,
                0,
                u32,
                u32,
                ModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    ModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ModeCfg {
            #[inline(always)]
            fn default() -> ModeCfg {
                <crate::RegValueT<ModeCfg_SPEC> as RegisterValue<_>>::new(1)
            }
        }
        pub mod mode_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ModeCfgCmdVideoMode_SPEC;
            pub type ModeCfgCmdVideoMode = crate::EnumBitfieldStruct<u8, ModeCfgCmdVideoMode_SPEC>;
            impl ModeCfgCmdVideoMode {
                #[doc = "(none)"]
                pub const CMDMODE: Self = Self::new(1);

                #[doc = "(none)"]
                pub const VIDMODE: Self = Self::new(0);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidModeCfg_SPEC;
        impl crate::sealed::RegSpec for VidModeCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures several aspects of Video mode operation, the transmission mode, switching to low-power in the middle of a frame, enabling acknowledge and whether to send commands in low-power."]
        pub type VidModeCfg = crate::RegValueT<VidModeCfg_SPEC>;

        impl VidModeCfg {
            #[doc = "This field indicates the video mode transmission type as follows:"]
            #[inline(always)]
            pub fn vid_mode_cfg_vid_mode_type(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                vid_mode_cfg::VidModeCfgVidModeType,
                vid_mode_cfg::VidModeCfgVidModeType,
                VidModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    vid_mode_cfg::VidModeCfgVidModeType,
                    vid_mode_cfg::VidModeCfgVidModeType,
                    VidModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_mode_cfg_rsvd_7_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3f,
                1,
                0,
                u8,
                u8,
                VidModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    VidModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When set to 1, this bit enables the return to low-power inside the VSA period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_vsa_en(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the return to low-power inside the VBP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_vbp_en(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the return to low-power inside the VFP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_vfp_en(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the return to low-power inside the VACT period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_vact_en(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the return to low-power inside the HBP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_hbp_en(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the return to low-power inside the HFP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_hfp_en(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the request for an acknowledge response at the end of a frame."]
            #[inline(always)]
            pub fn vid_mode_cfg_frame_bta_ack_en(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the command transmission only in low-power mode."]
            #[inline(always)]
            pub fn vid_mode_cfg_lp_cmd_en(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the video mode pattern generator."]
            #[inline(always)]
            pub fn vid_mode_cfg_vpg_en(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, VidModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,VidModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_mode_cfg_rsvd_19_17(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x7,
                1,
                0,
                u8,
                u8,
                VidModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    17,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    VidModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field is to select the pattern:"]
            #[inline(always)]
            pub fn vid_mode_cfg_vpg_mode(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x1,
                1,
                0,
                vid_mode_cfg::VidModeCfgVpgMode,
                vid_mode_cfg::VidModeCfgVpgMode,
                VidModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x1,
                    1,
                    0,
                    vid_mode_cfg::VidModeCfgVpgMode,
                    vid_mode_cfg::VidModeCfgVpgMode,
                    VidModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_mode_cfg_rsvd_23_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7,
                1,
                0,
                u8,
                u8,
                VidModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    VidModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates the color bar orientation as follows:"]
            #[inline(always)]
            pub fn vid_mode_cfg_vpg_orientation(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x1,
                1,
                0,
                vid_mode_cfg::VidModeCfgVpgOrientation,
                vid_mode_cfg::VidModeCfgVpgOrientation,
                VidModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x1,
                    1,
                    0,
                    vid_mode_cfg::VidModeCfgVpgOrientation,
                    vid_mode_cfg::VidModeCfgVpgOrientation,
                    VidModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_mode_cfg_rsvd_31_25(
                self,
            ) -> crate::common::RegisterField<
                25,
                0x7f,
                1,
                0,
                u8,
                u8,
                VidModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    25,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    VidModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidModeCfg {
            #[inline(always)]
            fn default() -> VidModeCfg {
                <crate::RegValueT<VidModeCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod vid_mode_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct VidModeCfgVidModeType_SPEC;
            pub type VidModeCfgVidModeType =
                crate::EnumBitfieldStruct<u8, VidModeCfgVidModeType_SPEC>;
            impl VidModeCfgVidModeType {
                #[doc = "(none)"]
                pub const VIDMODE_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const VIDMODE_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const VIDMODE_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const VIDMODE_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct VidModeCfgVpgMode_SPEC;
            pub type VidModeCfgVpgMode = crate::EnumBitfieldStruct<u8, VidModeCfgVpgMode_SPEC>;
            impl VidModeCfgVpgMode {
                #[doc = "(none)"]
                pub const BERPATTERN: Self = Self::new(1);

                #[doc = "(none)"]
                pub const COLORBAR: Self = Self::new(0);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct VidModeCfgVpgOrientation_SPEC;
            pub type VidModeCfgVpgOrientation =
                crate::EnumBitfieldStruct<u8, VidModeCfgVpgOrientation_SPEC>;
            impl VidModeCfgVpgOrientation {
                #[doc = "(none)"]
                pub const VPGORENT_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const VPGORENT_1: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidPktSize_SPEC;
        impl crate::sealed::RegSpec for VidPktSize_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the video packet size."]
        pub type VidPktSize = crate::RegValueT<VidPktSize_SPEC>;

        impl VidPktSize {
            #[doc = "This field configures the number of pixels in a single video packet.  - For 18-bit not loosely packed data types, this number must be a multiple of 4.  - For YCbCr data types, it must be a multiple of 2, as described in the DSI specification.  - For DSC24, this field configures the number of Bytes. Note that when using slices (i.e chunks) the minimum size packet size must be 3."]
            #[inline(always)]
            pub fn vid_pkt_size_vid_pkt_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3fff,
                1,
                0,
                u16,
                u16,
                VidPktSize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidPktSize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_size_rsvd_31_14(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x3ffff,
                1,
                0,
                u32,
                u32,
                VidPktSize_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    14,
                    0x3ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidPktSize_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidPktSize {
            #[inline(always)]
            fn default() -> VidPktSize {
                <crate::RegValueT<VidPktSize_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidNumChunks_SPEC;
        impl crate::sealed::RegSpec for VidNumChunks_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the number of chunks to use. The data in each chunk has the size provided by VID_PKT_SIZE."]
        pub type VidNumChunks = crate::RegValueT<VidNumChunks_SPEC>;

        impl VidNumChunks {
            #[doc = "This register configures the number of chunks to be transmitted during a Line period (a chunk is pair made of a video packet and a null packet). If set to 0 or 1, video line is still transmitted in a single packet. If set to 1 that packet is part of a chunk, meaning that a null packet follows it (if vid_null_size>0). Otherwise, multiple chunks are used to transmit each video line."]
            #[inline(always)]
            pub fn vid_num_chunks_vid_num_chunks(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                VidNumChunks_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidNumChunks_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_num_chunks_rsvd_31_13(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                VidNumChunks_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidNumChunks_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidNumChunks {
            #[inline(always)]
            fn default() -> VidNumChunks {
                <crate::RegValueT<VidNumChunks_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidNullSize_SPEC;
        impl crate::sealed::RegSpec for VidNullSize_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the size of null packets."]
        pub type VidNullSize = crate::RegValueT<VidNullSize_SPEC>;

        impl VidNullSize {
            #[doc = "This register configures the number of bytes inside a null packet. Setting to 0 disables null packets."]
            #[inline(always)]
            pub fn vid_null_size_vid_null_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                VidNullSize_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidNullSize_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_null_size_rsvd_31_13(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                VidNullSize_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidNullSize_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidNullSize {
            #[inline(always)]
            fn default() -> VidNullSize {
                <crate::RegValueT<VidNullSize_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidHsaTime_SPEC;
        impl crate::sealed::RegSpec for VidHsaTime_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the video HSA time."]
        pub type VidHsaTime = crate::RegValueT<VidHsaTime_SPEC>;

        impl VidHsaTime {
            #[doc = "This field configures the Horizontal Synchronism Active period in lane byte clock cycles."]
            #[inline(always)]
            pub fn vid_hsa_time_vid_hsa_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                VidHsaTime_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    VidHsaTime_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_hsa_time_rsvd_31_12(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xfffff,
                1,
                0,
                u32,
                u32,
                VidHsaTime_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    12,
                    0xfffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidHsaTime_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidHsaTime {
            #[inline(always)]
            fn default() -> VidHsaTime {
                <crate::RegValueT<VidHsaTime_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidHbpTime_SPEC;
        impl crate::sealed::RegSpec for VidHbpTime_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the video HBP time."]
        pub type VidHbpTime = crate::RegValueT<VidHbpTime_SPEC>;

        impl VidHbpTime {
            #[doc = "This field configures the Horizontal Back Porch period in lane byte clock cycles."]
            #[inline(always)]
            pub fn vid_hbp_time_vid_hbp_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                VidHbpTime_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    VidHbpTime_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_hbp_time_rsvd_31_12(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xfffff,
                1,
                0,
                u32,
                u32,
                VidHbpTime_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    12,
                    0xfffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidHbpTime_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidHbpTime {
            #[inline(always)]
            fn default() -> VidHbpTime {
                <crate::RegValueT<VidHbpTime_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidHlineTime_SPEC;
        impl crate::sealed::RegSpec for VidHlineTime_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the overall time for each video line."]
        pub type VidHlineTime = crate::RegValueT<VidHlineTime_SPEC>;

        impl VidHlineTime {
            #[doc = "This field configures the size of the total line time (HSA+HBP+HACT+HFP) counted in lane byte clock cycles."]
            #[inline(always)]
            pub fn vid_hline_time_vid_hline_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7fff,
                1,
                0,
                u16,
                u16,
                VidHlineTime_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidHlineTime_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_hline_time_rsvd_31_15(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1ffff,
                1,
                0,
                u32,
                u32,
                VidHlineTime_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidHlineTime_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidHlineTime {
            #[inline(always)]
            fn default() -> VidHlineTime {
                <crate::RegValueT<VidHlineTime_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVsaLines_SPEC;
        impl crate::sealed::RegSpec for VidVsaLines_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the VSA period."]
        pub type VidVsaLines = crate::RegValueT<VidVsaLines_SPEC>;

        impl VidVsaLines {
            #[doc = "This field configures the Vertical Synchronism Active period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vsa_lines_vsa_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                VidVsaLines_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVsaLines_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vsa_lines_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidVsaLines_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVsaLines_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVsaLines {
            #[inline(always)]
            fn default() -> VidVsaLines {
                <crate::RegValueT<VidVsaLines_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVbpLines_SPEC;
        impl crate::sealed::RegSpec for VidVbpLines_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the VBP period."]
        pub type VidVbpLines = crate::RegValueT<VidVbpLines_SPEC>;

        impl VidVbpLines {
            #[doc = "This field configures the Vertical Back Porch period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vbp_lines_vbp_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                VidVbpLines_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVbpLines_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vbp_lines_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidVbpLines_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVbpLines_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVbpLines {
            #[inline(always)]
            fn default() -> VidVbpLines {
                <crate::RegValueT<VidVbpLines_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVfpLines_SPEC;
        impl crate::sealed::RegSpec for VidVfpLines_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the VFP period."]
        pub type VidVfpLines = crate::RegValueT<VidVfpLines_SPEC>;

        impl VidVfpLines {
            #[doc = "This field configures the Vertical Front Porch period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vfp_lines_vfp_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                VidVfpLines_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVfpLines_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vfp_lines_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidVfpLines_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVfpLines_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVfpLines {
            #[inline(always)]
            fn default() -> VidVfpLines {
                <crate::RegValueT<VidVfpLines_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVactiveLines_SPEC;
        impl crate::sealed::RegSpec for VidVactiveLines_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the vertical resolution of video."]
        pub type VidVactiveLines = crate::RegValueT<VidVactiveLines_SPEC>;

        impl VidVactiveLines {
            #[doc = "This field configures the Vertical Active period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vactive_lines_v_active_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3fff,
                1,
                0,
                u16,
                u16,
                VidVactiveLines_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVactiveLines_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vactive_lines_rsvd_31_14(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x3ffff,
                1,
                0,
                u32,
                u32,
                VidVactiveLines_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    14,
                    0x3ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVactiveLines_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVactiveLines {
            #[inline(always)]
            fn default() -> VidVactiveLines {
                <crate::RegValueT<VidVactiveLines_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CmdModeCfg_SPEC;
        impl crate::sealed::RegSpec for CmdModeCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures several aspect of command mode operation, tearing effect, acknowledge for each packet and the speed mode to transmit each Data Type related to commands."]
        pub type CmdModeCfg = crate::RegValueT<CmdModeCfg_SPEC>;

        impl CmdModeCfg {
            #[doc = "When set to 1, this bit enables the tearing effect acknowledge request."]
            #[inline(always)]
            pub fn cmd_mode_cfg_tear_fx_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, CmdModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,CmdModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the acknowledge request after each packet transmission."]
            #[inline(always)]
            pub fn cmd_mode_cfg_ack_rqst_en(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, CmdModeCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,CmdModeCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_mode_cfg_rsvd_7_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3f,
                1,
                0,
                u8,
                u8,
                CmdModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    CmdModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic short write packet with zero parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_sw_0p_tx(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenSw0PTx,
                cmd_mode_cfg::CmdModeCfgGenSw0PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenSw0PTx,
                    cmd_mode_cfg::CmdModeCfgGenSw0PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic short write packet with one parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_sw_1p_tx(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenSw1PTx,
                cmd_mode_cfg::CmdModeCfgGenSw1PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    9,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenSw1PTx,
                    cmd_mode_cfg::CmdModeCfgGenSw1PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic short write packet with two parameters command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_sw_2p_tx(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenSw2PTx,
                cmd_mode_cfg::CmdModeCfgGenSw2PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    10,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenSw2PTx,
                    cmd_mode_cfg::CmdModeCfgGenSw2PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic short read packet with zero parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_sr_0p_tx(
                self,
            ) -> crate::common::RegisterField<
                11,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenSr0PTx,
                cmd_mode_cfg::CmdModeCfgGenSr0PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    11,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenSr0PTx,
                    cmd_mode_cfg::CmdModeCfgGenSr0PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic short read packet with one parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_sr_1p_tx(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenSr1PTx,
                cmd_mode_cfg::CmdModeCfgGenSr1PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenSr1PTx,
                    cmd_mode_cfg::CmdModeCfgGenSr1PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic short read packet with two parameters command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_sr_2p_tx(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenSr2PTx,
                cmd_mode_cfg::CmdModeCfgGenSr2PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    13,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenSr2PTx,
                    cmd_mode_cfg::CmdModeCfgGenSr2PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the Generic long write packet command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_gen_lw_tx(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgGenLwTx,
                cmd_mode_cfg::CmdModeCfgGenLwTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    14,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgGenLwTx,
                    cmd_mode_cfg::CmdModeCfgGenLwTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_mode_cfg_rsvd_15(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, CmdModeCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,CmdModeCfg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit configures the DCS short write packet with zero parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_dcs_sw_0p_tx(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgDcsSw0PTx,
                cmd_mode_cfg::CmdModeCfgDcsSw0PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgDcsSw0PTx,
                    cmd_mode_cfg::CmdModeCfgDcsSw0PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the DCS short write packet with one parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_dcs_sw_1p_tx(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgDcsSw1PTx,
                cmd_mode_cfg::CmdModeCfgDcsSw1PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    17,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgDcsSw1PTx,
                    cmd_mode_cfg::CmdModeCfgDcsSw1PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the DCS short read packet with zero parameter command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_dcs_sr_0p_tx(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgDcsSr0PTx,
                cmd_mode_cfg::CmdModeCfgDcsSr0PTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    18,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgDcsSr0PTx,
                    cmd_mode_cfg::CmdModeCfgDcsSr0PTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the DCS long write packet command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_dcs_lw_tx(
                self,
            ) -> crate::common::RegisterField<
                19,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgDcsLwTx,
                cmd_mode_cfg::CmdModeCfgDcsLwTx,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    19,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgDcsLwTx,
                    cmd_mode_cfg::CmdModeCfgDcsLwTx,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_mode_cfg_rsvd_23_20(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                CmdModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CmdModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This bit configures the maximum read packet size command transmission type:"]
            #[inline(always)]
            pub fn cmd_mode_cfg_max_rd_pkt_size(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x1,
                1,
                0,
                cmd_mode_cfg::CmdModeCfgMaxRdPktSize,
                cmd_mode_cfg::CmdModeCfgMaxRdPktSize,
                CmdModeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x1,
                    1,
                    0,
                    cmd_mode_cfg::CmdModeCfgMaxRdPktSize,
                    cmd_mode_cfg::CmdModeCfgMaxRdPktSize,
                    CmdModeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_mode_cfg_rsvd_31_25(
                self,
            ) -> crate::common::RegisterField<
                25,
                0x7f,
                1,
                0,
                u8,
                u8,
                CmdModeCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    25,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    CmdModeCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CmdModeCfg {
            #[inline(always)]
            fn default() -> CmdModeCfg {
                <crate::RegValueT<CmdModeCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod cmd_mode_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenSw0PTx_SPEC;
            pub type CmdModeCfgGenSw0PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenSw0PTx_SPEC>;
            impl CmdModeCfgGenSw0PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenSw1PTx_SPEC;
            pub type CmdModeCfgGenSw1PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenSw1PTx_SPEC>;
            impl CmdModeCfgGenSw1PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenSw2PTx_SPEC;
            pub type CmdModeCfgGenSw2PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenSw2PTx_SPEC>;
            impl CmdModeCfgGenSw2PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenSr0PTx_SPEC;
            pub type CmdModeCfgGenSr0PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenSr0PTx_SPEC>;
            impl CmdModeCfgGenSr0PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenSr1PTx_SPEC;
            pub type CmdModeCfgGenSr1PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenSr1PTx_SPEC>;
            impl CmdModeCfgGenSr1PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenSr2PTx_SPEC;
            pub type CmdModeCfgGenSr2PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenSr2PTx_SPEC>;
            impl CmdModeCfgGenSr2PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgGenLwTx_SPEC;
            pub type CmdModeCfgGenLwTx = crate::EnumBitfieldStruct<u8, CmdModeCfgGenLwTx_SPEC>;
            impl CmdModeCfgGenLwTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgDcsSw0PTx_SPEC;
            pub type CmdModeCfgDcsSw0PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgDcsSw0PTx_SPEC>;
            impl CmdModeCfgDcsSw0PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgDcsSw1PTx_SPEC;
            pub type CmdModeCfgDcsSw1PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgDcsSw1PTx_SPEC>;
            impl CmdModeCfgDcsSw1PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgDcsSr0PTx_SPEC;
            pub type CmdModeCfgDcsSr0PTx = crate::EnumBitfieldStruct<u8, CmdModeCfgDcsSr0PTx_SPEC>;
            impl CmdModeCfgDcsSr0PTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgDcsLwTx_SPEC;
            pub type CmdModeCfgDcsLwTx = crate::EnumBitfieldStruct<u8, CmdModeCfgDcsLwTx_SPEC>;
            impl CmdModeCfgDcsLwTx {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmdModeCfgMaxRdPktSize_SPEC;
            pub type CmdModeCfgMaxRdPktSize =
                crate::EnumBitfieldStruct<u8, CmdModeCfgMaxRdPktSize_SPEC>;
            impl CmdModeCfgMaxRdPktSize {
                #[doc = "(none)"]
                pub const HIGHSPEED: Self = Self::new(0);

                #[doc = "(none)"]
                pub const LOWPOWER: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct GenHdr_SPEC;
        impl crate::sealed::RegSpec for GenHdr_SPEC {
            type DataType = u32;
        }

        #[doc = "Sets the header for new packets sent using the Generic interface."]
        pub type GenHdr = crate::RegValueT<GenHdr_SPEC>;

        impl GenHdr {
            #[doc = "This field configures the packet Data Type of the header packet."]
            #[inline(always)]
            pub fn gen_hdr_gen_dt(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, GenHdr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,GenHdr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field configures the Virtual Channel ID of the header packet."]
            #[inline(always)]
            pub fn gen_hdr_gen_vc(
                self,
            ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, GenHdr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<6,0x3,1,0,u8,u8,GenHdr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field configures the least significant byte of the header packet\'s Word count for long packets or data 0 for short packets."]
            #[inline(always)]
            pub fn gen_hdr_gen_wc_lsbyte(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, GenHdr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,GenHdr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field configures the most significant byte of the header packet\'s word count for long packets or data 1 for short packets."]
            #[inline(always)]
            pub fn gen_hdr_gen_wc_msbyte(
                self,
            ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, GenHdr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xff,1,0,u8,u8,GenHdr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn gen_hdr_rsvd_31_24(
                self,
            ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, GenHdr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<24,0xff,1,0,u8,u8,GenHdr_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for GenHdr {
            #[inline(always)]
            fn default() -> GenHdr {
                <crate::RegValueT<GenHdr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct GenPldData_SPEC;
        impl crate::sealed::RegSpec for GenPldData_SPEC {
            type DataType = u32;
        }

        #[doc = "Sets the payload for packets sent using the Generic interface and, when read returns the contents of READ responses from the peripheral."]
        pub type GenPldData = crate::RegValueT<GenPldData_SPEC>;

        impl GenPldData {
            #[doc = "This field indicates byte 1 of the packet payload."]
            #[inline(always)]
            pub fn gen_pld_data_gen_pld_b1(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                GenPldData_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    GenPldData_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates byte 2 of the packet payload."]
            #[inline(always)]
            pub fn gen_pld_data_gen_pld_b2(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                GenPldData_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    GenPldData_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates byte 3 of the packet payload."]
            #[inline(always)]
            pub fn gen_pld_data_gen_pld_b3(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                GenPldData_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    GenPldData_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates byte 4 of the packet payload."]
            #[inline(always)]
            pub fn gen_pld_data_gen_pld_b4(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                GenPldData_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    GenPldData_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for GenPldData {
            #[inline(always)]
            fn default() -> GenPldData {
                <crate::RegValueT<GenPldData_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CmdPktStatus_SPEC;
        impl crate::sealed::RegSpec for CmdPktStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Contains information about the status of FIFOs related to DBI and Generic interface."]
        pub type CmdPktStatus = crate::RegValueT<CmdPktStatus_SPEC>;

        impl CmdPktStatus {
            #[doc = "This bit indicates the empty status of the generic command FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_cmd_empty(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the generic command FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_cmd_full(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the generic write payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_pld_w_empty(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the generic write payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_pld_w_full(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the generic read payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_pld_r_empty(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the generic read payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_pld_r_full(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit is set when a read command is issued and cleared when the entire response is stored in the FIFO for GENERIC interface."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_rd_cmd_busy(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_pkt_status_rsvd_7(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the DBI command FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_cmd_empy(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the DBI command FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_cmd_full(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the DBI write payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_pld_w_empty(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the DBI write payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_pld_w_full(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the DBI read payload"]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_pld_r_empty(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the DBI read payload FIFO."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_pld_r_full(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit is set when a read command is issued and cleared when the entire response is stored in the FIFO for DBI interface."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_rd_cmd_busy(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_pkt_status_rsvd_15(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the generic command internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_buff_cmd_empty(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the generic command internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_buff_cmd_full(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<17,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the generic payload internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_buff_pld_empty(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<18,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the generic payload internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_gen_buff_pld_full(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<19,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_pkt_status_rsvd_23_20(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                CmdPktStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CmdPktStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This bit indicates the empty status of the DBI command internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_buff_cmd_empty(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<24,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the DBI command internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_buff_cmd_full(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<25,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of the DBI payload internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_buff_pld_empty(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<26,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the DBI payload internal buffer."]
            #[inline(always)]
            pub fn cmd_pkt_status_dbi_buff_pld_full(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, CmdPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<27,1,0,CmdPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cmd_pkt_status_rsvd_31_28(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                CmdPktStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CmdPktStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CmdPktStatus {
            #[inline(always)]
            fn default() -> CmdPktStatus {
                <crate::RegValueT<CmdPktStatus_SPEC> as RegisterValue<_>>::new(84219157)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ToCntCfg_SPEC;
        impl crate::sealed::RegSpec for ToCntCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures counters that trigger timeout errors. These are used to warn the system of a failure, through an interrupt, and restart the controller in case of unexpected situations that cause deadlock conditions."]
        pub type ToCntCfg = crate::RegValueT<ToCntCfg_SPEC>;

        impl ToCntCfg {
            #[doc = "This field configures the timeout counter that triggers a low-power reception timeout contention detection (measured in TO_CLK_DIVISION cycles)."]
            #[inline(always)]
            pub fn to_cnt_cfg_lprx_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                ToCntCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    ToCntCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field configures the timeout counter that triggers a high-speed transmission timeout contention detection (measured in TO_CLK_DIVISION cycles).  If using non-burst mode and there is not sufficient time to switch from high-speed to low-power and back in the period which is from one line data finishing to the next line sync start, the DSI link returns low-power state once per frame, then you should configure the TO_CLK_DIVISION and hstx_to_cnt to satisfy the following formula: hstx_to_cnt * lanebyteclkperiod * TO_CLK_DIVISION >= the time of one FRAME data transmission * (1 + 10 percent)  In burst mode, RGB pixel packets are time-compressed, leaving more time during a scan line. So if in burst mode and there is sufficient time to switch from high-speed to low-power and back in the period of time from one line data finishing to the next line sync start, the DSI link can return low-power mode and back in this time interval to save power. If you choose so, you should configure the TO_CLK_DIVISION and hstx_to_cnt to satisfy the following formula: hstx_to_cnt * lanebyteclkperiod * TO_CLK_DIVISION >= the time of one LINE data transmission * (1 + 10 percent)"]
            #[inline(always)]
            pub fn to_cnt_cfg_hstx_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                ToCntCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    ToCntCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ToCntCfg {
            #[inline(always)]
            fn default() -> ToCntCfg {
                <crate::RegValueT<ToCntCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct HsRdToCnt_SPEC;
        impl crate::sealed::RegSpec for HsRdToCnt_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Peripheral Response timeout after high-speed Read operations."]
        pub type HsRdToCnt = crate::RegValueT<HsRdToCnt_SPEC>;

        impl HsRdToCnt {
            #[doc = "This field sets a period for which DWC_mipi_dsi_host keeps the link still, after sending a high-speed Read operation. This period is measured in cycles of lanebyteclk, starts to count when the D-PHY enters stop state and causes no interrupts."]
            #[inline(always)]
            pub fn hs_rd_to_cnt_hs_rd_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                HsRdToCnt_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    HsRdToCnt_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn hs_rd_to_cnt_rsvd_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                HsRdToCnt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    HsRdToCnt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for HsRdToCnt {
            #[inline(always)]
            fn default() -> HsRdToCnt {
                <crate::RegValueT<HsRdToCnt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LpRdToCnt_SPEC;
        impl crate::sealed::RegSpec for LpRdToCnt_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Peripheral Response timeout after low-power Read operations."]
        pub type LpRdToCnt = crate::RegValueT<LpRdToCnt_SPEC>;

        impl LpRdToCnt {
            #[doc = "This field sets a period for which DWC_mipi_dsi_host keeps the link still, after sending a low-power Read operation. This period is measured in cycles of lanebyteclk, starts to count when the D-PHY enters stop state and causes no interrupts."]
            #[inline(always)]
            pub fn lp_rd_to_cnt_lp_rd_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                LpRdToCnt_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    LpRdToCnt_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn lp_rd_to_cnt_rsvd_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                LpRdToCnt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    LpRdToCnt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LpRdToCnt {
            #[inline(always)]
            fn default() -> LpRdToCnt {
                <crate::RegValueT<LpRdToCnt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct HsWrToCnt_SPEC;
        impl crate::sealed::RegSpec for HsWrToCnt_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Peripheral Response timeout after high-speed Write operations."]
        pub type HsWrToCnt = crate::RegValueT<HsWrToCnt_SPEC>;

        impl HsWrToCnt {
            #[doc = "This field sets a period for which DWC_mipi_dsi_host keeps the link still, after sending a high-speed Write operation. This period is measured in cycles of lanebyteclk, starts to count when the D-PHY enters stop state and causes no interrupts."]
            #[inline(always)]
            pub fn hs_wr_to_cnt_hs_wr_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                HsWrToCnt_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    HsWrToCnt_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn hs_wr_to_cnt_rsvd_23_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                HsWrToCnt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    HsWrToCnt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn hs_wr_to_cnt_rsvd_24(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, HsWrToCnt_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<24,1,0,HsWrToCnt_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn hs_wr_to_cnt_rsvd_31_25(
                self,
            ) -> crate::common::RegisterField<
                25,
                0x7f,
                1,
                0,
                u8,
                u8,
                HsWrToCnt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    25,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    HsWrToCnt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for HsWrToCnt {
            #[inline(always)]
            fn default() -> HsWrToCnt {
                <crate::RegValueT<HsWrToCnt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LpWrToCnt_SPEC;
        impl crate::sealed::RegSpec for LpWrToCnt_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Peripheral Response timeout after low-power Write operations."]
        pub type LpWrToCnt = crate::RegValueT<LpWrToCnt_SPEC>;

        impl LpWrToCnt {
            #[doc = "This field sets a period for which DWC_mipi_dsi_host keeps the link still, after sending a low-power Write operation. This period is measured in cycles of lanebyteclk, starts to count when the D-PHY enters stop state and causes no interrupts."]
            #[inline(always)]
            pub fn lp_wr_to_cnt_lp_wr_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                LpWrToCnt_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    LpWrToCnt_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn lp_wr_to_cnt_rsvd_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                LpWrToCnt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    LpWrToCnt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LpWrToCnt {
            #[inline(always)]
            fn default() -> LpWrToCnt {
                <crate::RegValueT<LpWrToCnt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct BtaToCnt_SPEC;
        impl crate::sealed::RegSpec for BtaToCnt_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the Peripheral Response timeout after Bus Turnaround completion."]
        pub type BtaToCnt = crate::RegValueT<BtaToCnt_SPEC>;

        impl BtaToCnt {
            #[doc = "This field sets a period for which DWC_mipi_dsi_host keeps the link still, after completing a Bus Turnaround. This period is measured in cycles of lanebyteclk, starts to count when the D-PHY enters stop state and causes no interrupts."]
            #[inline(always)]
            pub fn bta_to_cnt_bta_to_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                BtaToCnt_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    BtaToCnt_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn bta_to_cnt_rsvd_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                BtaToCnt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    BtaToCnt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for BtaToCnt {
            #[inline(always)]
            fn default() -> BtaToCnt {
                <crate::RegValueT<BtaToCnt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Sdf3D_SPEC;
        impl crate::sealed::RegSpec for Sdf3D_SPEC {
            type DataType = u32;
        }

        #[doc = "Stores 3D control information for VSS packets in video mode."]
        pub type Sdf3D = crate::RegValueT<Sdf3D_SPEC>;

        impl Sdf3D {
            #[doc = "This field defines 3D Mode On/Off and Display Orientation:"]
            #[inline(always)]
            pub fn sdf_3d_mode_3d(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                sdf_3d::Sdf3DMode3D,
                sdf_3d::Sdf3DMode3D,
                Sdf3D_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    sdf_3d::Sdf3DMode3D,
                    sdf_3d::Sdf3DMode3D,
                    Sdf3D_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field defines 3D Image Format:"]
            #[inline(always)]
            pub fn sdf_3d_format_3d(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3,
                1,
                0,
                sdf_3d::Sdf3DFormat3D,
                sdf_3d::Sdf3DFormat3D,
                Sdf3D_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3,
                    1,
                    0,
                    sdf_3d::Sdf3DFormat3D,
                    sdf_3d::Sdf3DFormat3D,
                    Sdf3D_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This field defines whether there is a second VSYNC pulse between Left and Right Images, when 3D Image Format is Frame-based:"]
            #[inline(always)]
            pub fn sdf_3d_second_vsync(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x1,
                1,
                0,
                sdf_3d::Sdf3DSecondVsync,
                sdf_3d::Sdf3DSecondVsync,
                Sdf3D_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x1,
                    1,
                    0,
                    sdf_3d::Sdf3DSecondVsync,
                    sdf_3d::Sdf3DSecondVsync,
                    Sdf3D_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "This bit defines the left/right order:"]
            #[inline(always)]
            pub fn sdf_3d_right_first(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                sdf_3d::Sdf3DRightFirst,
                sdf_3d::Sdf3DRightFirst,
                Sdf3D_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    sdf_3d::Sdf3DRightFirst,
                    sdf_3d::Sdf3DRightFirst,
                    Sdf3D_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn sdf_3d_rsvd_15_6(
                self,
            ) -> crate::common::RegisterField<6, 0x3ff, 1, 0, u16, u16, Sdf3D_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<6,0x3ff,1,0,u16,u16,Sdf3D_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When set, causes the next VSS packet to include 3D control payload in every VSS packet."]
            #[inline(always)]
            pub fn sdf_3d_send_3d_cfg(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Sdf3D_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Sdf3D_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn sdf_3d_rsvd_31_17(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Sdf3D_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    17,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Sdf3D_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Sdf3D {
            #[inline(always)]
            fn default() -> Sdf3D {
                <crate::RegValueT<Sdf3D_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod sdf_3d {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DMode3D_SPEC;
            pub type Sdf3DMode3D = crate::EnumBitfieldStruct<u8, Sdf3DMode3D_SPEC>;
            impl Sdf3DMode3D {
                #[doc = "(none)"]
                pub const MODE_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const MODE_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const MODE_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const MODE_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DFormat3D_SPEC;
            pub type Sdf3DFormat3D = crate::EnumBitfieldStruct<u8, Sdf3DFormat3D_SPEC>;
            impl Sdf3DFormat3D {
                #[doc = "(none)"]
                pub const FRAME: Self = Self::new(1);

                #[doc = "(none)"]
                pub const LINE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const PIXEL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const RSVD: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DSecondVsync_SPEC;
            pub type Sdf3DSecondVsync = crate::EnumBitfieldStruct<u8, Sdf3DSecondVsync_SPEC>;
            impl Sdf3DSecondVsync {
                #[doc = "(none)"]
                pub const NOSYNC: Self = Self::new(0);

                #[doc = "(none)"]
                pub const SYNC: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DRightFirst_SPEC;
            pub type Sdf3DRightFirst = crate::EnumBitfieldStruct<u8, Sdf3DRightFirst_SPEC>;
            impl Sdf3DRightFirst {
                #[doc = "(none)"]
                pub const LFIRST: Self = Self::new(0);

                #[doc = "(none)"]
                pub const RFIRST: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LpclkCtrl_SPEC;
        impl crate::sealed::RegSpec for LpclkCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the possibility for using non continuous clock in the clock lane."]
        pub type LpclkCtrl = crate::RegValueT<LpclkCtrl_SPEC>;

        impl LpclkCtrl {
            #[doc = "This bit controls the D-PHY PPI txrequestclkhs signal."]
            #[inline(always)]
            pub fn lpclk_ctrl_phy_txrequestclkhs(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, LpclkCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,LpclkCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This bit enables the automatic mechanism to stop providing clock in the clock lane when time allows."]
            #[inline(always)]
            pub fn lpclk_ctrl_auto_clklane_ctrl(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, LpclkCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,LpclkCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn lpclk_ctrl_rsvd_31_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                LpclkCtrl_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    LpclkCtrl_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LpclkCtrl {
            #[inline(always)]
            fn default() -> LpclkCtrl {
                <crate::RegValueT<LpclkCtrl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyTmrLpclkCfg_SPEC;
        impl crate::sealed::RegSpec for PhyTmrLpclkCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Sets the time that DWC_mipi_dsi_host assumes in calculations for the clock lane to switch between high-speed and low-power."]
        pub type PhyTmrLpclkCfg = crate::RegValueT<PhyTmrLpclkCfg_SPEC>;

        impl PhyTmrLpclkCfg {
            #[doc = "This field configures the maximum time that the D-PHY clock lane takes to go from low-power to high-speed transmission measured in lane byte clock cycles."]
            #[inline(always)]
            pub fn phy_tmr_lpclk_cfg_phy_clklp2hs_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PhyTmrLpclkCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyTmrLpclkCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tmr_lpclk_cfg_rsvd_15_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3f,
                1,
                0,
                u8,
                u8,
                PhyTmrLpclkCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTmrLpclkCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field configures the maximum time that the D-PHY clock lane takes to go from high-speed to low-power transmission measured in lane byte clock cycles."]
            #[inline(always)]
            pub fn phy_tmr_lpclk_cfg_phy_clkhs2lp_time(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PhyTmrLpclkCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyTmrLpclkCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tmr_lpclk_cfg_rsvd_31_26(
                self,
            ) -> crate::common::RegisterField<
                26,
                0x3f,
                1,
                0,
                u8,
                u8,
                PhyTmrLpclkCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    26,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTmrLpclkCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyTmrLpclkCfg {
            #[inline(always)]
            fn default() -> PhyTmrLpclkCfg {
                <crate::RegValueT<PhyTmrLpclkCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyTmrCfg_SPEC;
        impl crate::sealed::RegSpec for PhyTmrCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Sets the time that DWC_mipi_dsi_host assumes in calculations for the data lanes to switch between high-speed and low-power."]
        pub type PhyTmrCfg = crate::RegValueT<PhyTmrCfg_SPEC>;

        impl PhyTmrCfg {
            #[doc = "This field configures the maximum time that the D-PHY data lanes take to go from low-power to high-speed transmission measured in lane byte clock cycles."]
            #[inline(always)]
            pub fn phy_tmr_cfg_phy_lp2hs_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PhyTmrCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyTmrCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tmr_cfg_rsvd_15_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3f,
                1,
                0,
                u8,
                u8,
                PhyTmrCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTmrCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field configures the maximum time that the D-PHY data lanes take to go from high-speed to low-power transmission measured in lane byte clock cycles."]
            #[inline(always)]
            pub fn phy_tmr_cfg_phy_hs2lp_time(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PhyTmrCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyTmrCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tmr_cfg_rsvd_31_26(
                self,
            ) -> crate::common::RegisterField<
                26,
                0x3f,
                1,
                0,
                u8,
                u8,
                PhyTmrCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    26,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTmrCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyTmrCfg {
            #[inline(always)]
            fn default() -> PhyTmrCfg {
                <crate::RegValueT<PhyTmrCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyRstz_SPEC;
        impl crate::sealed::RegSpec for PhyRstz_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls resets and the PLL of the D-PHY."]
        pub type PhyRstz = crate::RegValueT<PhyRstz_SPEC>;

        impl PhyRstz {
            #[doc = "When set to 0, this bit places the complete D-PHY macro in power-down state."]
            #[inline(always)]
            pub fn phy_rstz_phy_shutdownz(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PhyRstz_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PhyRstz_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 0, this bit places the digital section of the D-PHY in the reset state."]
            #[inline(always)]
            pub fn phy_rstz_phy_rstz(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, PhyRstz_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,PhyRstz_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When set to 1, this bit enables the D-PHY Clock Lane Module."]
            #[inline(always)]
            pub fn phy_rstz_phy_enableclk(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, PhyRstz_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,PhyRstz_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When the D-PHY is in ULPS, this bit enables the D-PHY PLL."]
            #[inline(always)]
            pub fn phy_rstz_phy_forcepll(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, PhyRstz_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,PhyRstz_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_rstz_rsvd_31_4(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                PhyRstz_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyRstz_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyRstz {
            #[inline(always)]
            fn default() -> PhyRstz {
                <crate::RegValueT<PhyRstz_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyIfCfg_SPEC;
        impl crate::sealed::RegSpec for PhyIfCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the number of active lanes and the minimum time to remain in stop state."]
        pub type PhyIfCfg = crate::RegValueT<PhyIfCfg_SPEC>;

        impl PhyIfCfg {
            #[doc = "This field configures the number of active data lanes:"]
            #[inline(always)]
            pub fn phy_if_cfg_n_lanes(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                phy_if_cfg::PhyIfCfgNLanes,
                phy_if_cfg::PhyIfCfgNLanes,
                PhyIfCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    phy_if_cfg::PhyIfCfgNLanes,
                    phy_if_cfg::PhyIfCfgNLanes,
                    PhyIfCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_if_cfg_rsvd_7_2(
                self,
            ) -> crate::common::RegisterField<2, 0x3f, 1, 0, u8, u8, PhyIfCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<2,0x3f,1,0,u8,u8,PhyIfCfg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This field configures the minimum time PHY needs to stay in StopState before requesting an high-speed transmission"]
            #[inline(always)]
            pub fn phy_if_cfg_phy_stop_wait_time(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, PhyIfCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    PhyIfCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_if_cfg_rsvd_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                PhyIfCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyIfCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyIfCfg {
            #[inline(always)]
            fn default() -> PhyIfCfg {
                <crate::RegValueT<PhyIfCfg_SPEC> as RegisterValue<_>>::new(1)
            }
        }
        pub mod phy_if_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct PhyIfCfgNLanes_SPEC;
            pub type PhyIfCfgNLanes = crate::EnumBitfieldStruct<u8, PhyIfCfgNLanes_SPEC>;
            impl PhyIfCfgNLanes {
                #[doc = "(none)"]
                pub const FOURLANES: Self = Self::new(3);

                #[doc = "(none)"]
                pub const ONELANES: Self = Self::new(0);

                #[doc = "(none)"]
                pub const THREELANES: Self = Self::new(2);

                #[doc = "(none)"]
                pub const TWOLANES: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyUlpsCtrl_SPEC;
        impl crate::sealed::RegSpec for PhyUlpsCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures entering and leaving ULPS in the D-PHY."]
        pub type PhyUlpsCtrl = crate::RegValueT<PhyUlpsCtrl_SPEC>;

        impl PhyUlpsCtrl {
            #[doc = "ULPS mode Request on clock lane."]
            #[inline(always)]
            pub fn phy_ulps_ctrl_phy_txrequlpsclk(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PhyUlpsCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PhyUlpsCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "ULPS mode Exit on clock lane."]
            #[inline(always)]
            pub fn phy_ulps_ctrl_phy_txexitulpsclk(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, PhyUlpsCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,PhyUlpsCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "ULPS mode Request on all active data lanes."]
            #[inline(always)]
            pub fn phy_ulps_ctrl_phy_txrequlpslan(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, PhyUlpsCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,PhyUlpsCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "ULPS mode Exit on all active data lanes."]
            #[inline(always)]
            pub fn phy_ulps_ctrl_phy_txexitulpslan(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, PhyUlpsCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,PhyUlpsCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_ulps_ctrl_rsvd_31_4(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                PhyUlpsCtrl_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyUlpsCtrl_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyUlpsCtrl {
            #[inline(always)]
            fn default() -> PhyUlpsCtrl {
                <crate::RegValueT<PhyUlpsCtrl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyTxTriggers_SPEC;
        impl crate::sealed::RegSpec for PhyTxTriggers_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures the pins that activate triggers in the D-PHY."]
        pub type PhyTxTriggers = crate::RegValueT<PhyTxTriggers_SPEC>;

        impl PhyTxTriggers {
            #[doc = "This field controls the trigger transmissions."]
            #[inline(always)]
            pub fn phy_tx_triggers_phy_tx_triggers(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                PhyTxTriggers_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTxTriggers_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tx_triggers_rsvd_31_4(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                PhyTxTriggers_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyTxTriggers_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyTxTriggers {
            #[inline(always)]
            fn default() -> PhyTxTriggers {
                <crate::RegValueT<PhyTxTriggers_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyStatus_SPEC;
        impl crate::sealed::RegSpec for PhyStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Contains information about the status of the D-PHY."]
        pub type PhyStatus = crate::RegValueT<PhyStatus_SPEC>;

        impl PhyStatus {
            #[doc = "This bit indicates the status of phylock D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_lock(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of phydirection D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_direction(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of phystopstateclklane D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_stopstateclklane(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of phyulpsactivenotclk D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_ulpsactivenotclk(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of phystopstate0lane D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_stopstate0lane(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of ulpsactivenot0lane D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_ulpsactivenot0lane(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of rxulpsesc0lane D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_rxulpsesc0lane(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of phystopstate1lane D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_stopstate1lane(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the status of ulpsactivenot1lane D-PHY signal."]
            #[inline(always)]
            pub fn phy_status_phy_ulpsactivenot1lane(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_status_rsvd_9(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_status_rsvd_10(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_status_rsvd_11(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_status_rsvd_12(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, PhyStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,PhyStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_status_rsvd_31_13(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                PhyStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyStatus {
            #[inline(always)]
            fn default() -> PhyStatus {
                <crate::RegValueT<PhyStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyTstCtrl0_SPEC;
        impl crate::sealed::RegSpec for PhyTstCtrl0_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls clock and clear pins of the D-PHY vendor specific interface."]
        pub type PhyTstCtrl0 = crate::RegValueT<PhyTstCtrl0_SPEC>;

        impl PhyTstCtrl0 {
            #[doc = "PHY test interface clear (active high)."]
            #[inline(always)]
            pub fn phy_tst_ctrl0_phy_testclr(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PhyTstCtrl0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PhyTstCtrl0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This bit is used to clock the TESTDIN bus into the D-PHY."]
            #[inline(always)]
            pub fn phy_tst_ctrl0_phy_testclk(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, PhyTstCtrl0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,PhyTstCtrl0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tst_ctrl0_rsvd_31_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                PhyTstCtrl0_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyTstCtrl0_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyTstCtrl0 {
            #[inline(always)]
            fn default() -> PhyTstCtrl0 {
                <crate::RegValueT<PhyTstCtrl0_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyTstCtrl1_SPEC;
        impl crate::sealed::RegSpec for PhyTstCtrl1_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls data and enable pins of the D-PHY vendor specific interface."]
        pub type PhyTstCtrl1 = crate::RegValueT<PhyTstCtrl1_SPEC>;

        impl PhyTstCtrl1 {
            #[doc = "PHY test interface input 8-bit data bus for internal register programming and test functionalities access."]
            #[inline(always)]
            pub fn phy_tst_ctrl1_phy_testdin(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                PhyTstCtrl1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTstCtrl1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "PHY output 8-bit data bus for read-back and internal probing functionalities."]
            #[inline(always)]
            pub fn phy_tst_ctrl1_pht_testdout(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                PhyTstCtrl1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    PhyTstCtrl1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "PHY test interface operation selector:"]
            #[inline(always)]
            pub fn phy_tst_ctrl1_phy_testen(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1,
                1,
                0,
                phy_tst_ctrl1::PhyTstCtrl1PhyTesten,
                phy_tst_ctrl1::PhyTstCtrl1PhyTesten,
                PhyTstCtrl1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1,
                    1,
                    0,
                    phy_tst_ctrl1::PhyTstCtrl1PhyTesten,
                    phy_tst_ctrl1::PhyTstCtrl1PhyTesten,
                    PhyTstCtrl1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "PHY BiDIR MUX selector"]
            #[inline(always)]
            pub fn phy_tst_ctrl1_phy_testsel(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, PhyTstCtrl1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,PhyTstCtrl1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tst_ctrl1_rsvd_31_18(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3fff,
                1,
                0,
                u16,
                u16,
                PhyTstCtrl1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyTstCtrl1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyTstCtrl1 {
            #[inline(always)]
            fn default() -> PhyTstCtrl1 {
                <crate::RegValueT<PhyTstCtrl1_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod phy_tst_ctrl1 {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct PhyTstCtrl1PhyTesten_SPEC;
            pub type PhyTstCtrl1PhyTesten =
                crate::EnumBitfieldStruct<u8, PhyTstCtrl1PhyTesten_SPEC>;
            impl PhyTstCtrl1PhyTesten {
                #[doc = "(none)"]
                pub const WRITEADDR: Self = Self::new(1);

                #[doc = "(none)"]
                pub const WRITEDATA: Self = Self::new(0);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntSt0_SPEC;
        impl crate::sealed::RegSpec for IntSt0_SPEC {
            type DataType = u32;
        }

        #[doc = "Contains the status of interrupt sources from acknowledge reports and the D-PHY."]
        pub type IntSt0 = crate::RegValueT<IntSt0_SPEC>;

        impl IntSt0 {
            #[doc = "This bit retrieves the SoT error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the SoT Sync error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the EoT Sync error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the Escape Mode Entry Command error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the low-power Transmit Sync error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_4(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the Peripheral Timeout error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_5(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the False Control error from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_6(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the Contention Detected error from the Acknownledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_7(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the ECC error, single-bit (detected and corrected) from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_8(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the ECC error, multi-bit (detected, not corrected) from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_9(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the checksum error (long packet only) from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_10(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the not recognized DSI data type from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_11(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the DSI VC ID Invalid from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_12(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the invalid transmission length from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_13(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_st0_ack_with_err_14(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit retrieves the DSI protocol violation from the Acknowledge error report."]
            #[inline(always)]
            pub fn int_st0_ack_with_err_15(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates ErrEsc escape entry error from Lane 0."]
            #[inline(always)]
            pub fn int_st0_dphy_errors_0(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates ErrSyncEsc low-power data transmission synchronization error from Lane 0."]
            #[inline(always)]
            pub fn int_st0_dphy_errors_1(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<17,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates control error ErrControl from Lane 0."]
            #[inline(always)]
            pub fn int_st0_dphy_errors_2(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<18,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates LP0 contention error ErrContentionLP0 from Lane 0."]
            #[inline(always)]
            pub fn int_st0_dphy_errors_3(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<19,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates LP1 contention error ErrContentionLP1 from Lane 0."]
            #[inline(always)]
            pub fn int_st0_dphy_errors_4(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, IntSt0_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<20,1,0,IntSt0_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_st0_rsvd_31_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                IntSt0_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    IntSt0_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntSt0 {
            #[inline(always)]
            fn default() -> IntSt0 {
                <crate::RegValueT<IntSt0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntSt1_SPEC;
        impl crate::sealed::RegSpec for IntSt1_SPEC {
            type DataType = u32;
        }

        #[doc = "Contains the status of interrupt sources related to timeouts, ECC, CRC, packet size, EoTp, Generic and DBI interfaces."]
        pub type IntSt1 = crate::RegValueT<IntSt1_SPEC>;

        impl IntSt1 {
            #[doc = "This bit indicates that the high-speed transmission timeout counter reached the end and contention has been detected."]
            #[inline(always)]
            pub fn int_st1_to_hs_tx(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the low-power reception timeout counter reached the end and contention has been detected."]
            #[inline(always)]
            pub fn int_st1_to_lp_rx(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the ECC single error has been detected and corrected in a received packet."]
            #[inline(always)]
            pub fn int_st1_ecc_single_err(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the ECC multiple error has been detected in a received packet."]
            #[inline(always)]
            pub fn int_st1_ecc_multpl_err(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the CRC error has been detected in the received packet payload."]
            #[inline(always)]
            pub fn int_st1_crc_err(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the packet size error has been detected during the packet reception."]
            #[inline(always)]
            pub fn int_st1_pkt_size_err(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the EoTp packet has not been received at the end of the incoming peripheral transmission."]
            #[inline(always)]
            pub fn int_st1_eopt_err(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that during a DPI pixel line storage, the payload FIFO becomes full and the data stored is corrupted."]
            #[inline(always)]
            pub fn int_st1_dpi_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the system tried to write a command through the Generic interface and the FIFO is full. Therefore, the command is not written."]
            #[inline(always)]
            pub fn int_st1_gen_cmd_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the system tried to write a payload data through the Generic interface and the FIFO is full. Therefore, the payload is not written."]
            #[inline(always)]
            pub fn int_st1_gen_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that during a Generic interface packet build, the payload FIFO becomes empty and corrupt data is sent."]
            #[inline(always)]
            pub fn int_st1_gen_pld_send_err(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that during a DCS read data, the payload FIFO becomes empty and the data sent to the interface is corrupted."]
            #[inline(always)]
            pub fn int_st1_gen_pld_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that during a generic interface packet read back, the payload FIFO becomes full and the received data is corrupted."]
            #[inline(always)]
            pub fn int_st1_gen_pld_recev_err(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the system tried to write a command through the DBI but the command FIFO is full. Therefore, the command is not written."]
            #[inline(always)]
            pub fn int_st1_dbi_cmd_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that the system tried to write the payload data through the DBI interface and the FIFO is full. Therefore, the command is not written."]
            #[inline(always)]
            pub fn int_st1_dbi_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that during a DCS read data, the payload FIFO goes empty and the data sent to the interface is corrupted."]
            #[inline(always)]
            pub fn int_st1_dbi_pld_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that during a DBI read back packet, the payload FIFO becomes full and the received data is corrupted."]
            #[inline(always)]
            pub fn int_st1_dbi_pld_recv_err(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that an attempt to write an illegal command on the DBI interface is made and the controller is blocked by transmission."]
            #[inline(always)]
            pub fn int_st1_dbi_ilegal_comm_err(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<17,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_st1_rsvd_18(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<18,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates that an underflow has occurred when reading payload to build DSI packet for video mode"]
            #[inline(always)]
            pub fn int_st1_dpi_buff_pld_under(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<19,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_st1_rsvd_20(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, IntSt1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<20,1,0,IntSt1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_st1_rsvd_31_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                IntSt1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    IntSt1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntSt1 {
            #[inline(always)]
            fn default() -> IntSt1 {
                <crate::RegValueT<IntSt1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntMsk0_SPEC;
        impl crate::sealed::RegSpec for IntMsk0_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures masks for the sources of interrupts that affect the INT_ST0 register. Write 1 to un-mask each error report."]
        pub type IntMsk0 = crate::RegValueT<IntMsk0_SPEC>;

        impl IntMsk0 {
            #[doc = "Mask for ack_with_err_0"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_1"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_2"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_3"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_4"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_4(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_5"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_5(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_6"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_6(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_7"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_7(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_8"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_8(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_9"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_9(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_10"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_10(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_11"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_11(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_12"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_12(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_13"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_13(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_14"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_14(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ack_with_err_15"]
            #[inline(always)]
            pub fn int_msk0_mask_ack_with_err_15(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dphy_errors_0"]
            #[inline(always)]
            pub fn int_msk0_mask_dphy_errors_0(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dphy_errors_1"]
            #[inline(always)]
            pub fn int_msk0_mask_dphy_errors_1(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dphy_errors_2"]
            #[inline(always)]
            pub fn int_msk0_mask_dphy_errors_2(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dphy_errors_3"]
            #[inline(always)]
            pub fn int_msk0_mask_dphy_errors_3(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dphy_errors_4"]
            #[inline(always)]
            pub fn int_msk0_mask_dphy_errors_4(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, IntMsk0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,IntMsk0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_msk0_rsvd_31_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                IntMsk0_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    IntMsk0_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntMsk0 {
            #[inline(always)]
            fn default() -> IntMsk0 {
                <crate::RegValueT<IntMsk0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntMsk1_SPEC;
        impl crate::sealed::RegSpec for IntMsk1_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures masks for the sources of interrupts that affect the INT_ST1 register."]
        pub type IntMsk1 = crate::RegValueT<IntMsk1_SPEC>;

        impl IntMsk1 {
            #[doc = "Mask for to_hs_tx"]
            #[inline(always)]
            pub fn int_msk1_mask_to_hs_tx(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for to_lp_rx"]
            #[inline(always)]
            pub fn int_msk1_mask_to_lp_rx(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ecc_single_err"]
            #[inline(always)]
            pub fn int_msk1_mask_ecc_single_err(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for ecc_multpl_err"]
            #[inline(always)]
            pub fn int_msk1_mask_ecc_multpl_err(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for crc_err"]
            #[inline(always)]
            pub fn int_msk1_mask_crc_err(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for pkt_size_err"]
            #[inline(always)]
            pub fn int_msk1_mask_pkt_size_err(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for eopt_err"]
            #[inline(always)]
            pub fn int_msk1_mask_eopt_err(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dpi_pld_wr_err"]
            #[inline(always)]
            pub fn int_msk1_mask_dpi_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for gen_cmd_wr_err"]
            #[inline(always)]
            pub fn int_msk1_mask_gen_cmd_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for gen_pld_wr_err"]
            #[inline(always)]
            pub fn int_msk1_mask_gen_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for gen_pld_send_err"]
            #[inline(always)]
            pub fn int_msk1_mask_gen_pld_send_err(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for gen_pld_rd_err"]
            #[inline(always)]
            pub fn int_msk1_mask_gen_pld_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for gen_pld_recev_err"]
            #[inline(always)]
            pub fn int_msk1_mask_gen_pld_recev_err(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dbi_cmd_wr_err"]
            #[inline(always)]
            pub fn int_msk1_mask_dbi_cmd_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dbi_pld_wr_err"]
            #[inline(always)]
            pub fn int_msk1_mask_dbi_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dbi_pld_rd_err"]
            #[inline(always)]
            pub fn int_msk1_mask_dbi_pld_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dbi_pld_recv_err"]
            #[inline(always)]
            pub fn int_msk1_mask_dbi_pld_recv_err(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for dbi_ilegal_comm_err"]
            #[inline(always)]
            pub fn int_msk1_mask_dbi_ilegal_comm_err(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_msk1_rsvd_18(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, IntMsk1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<18,1,0,IntMsk1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Mask for dpi_buff_pld_under"]
            #[inline(always)]
            pub fn int_msk1_mask_dpi_buff_pld_under(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, IntMsk1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,IntMsk1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_msk1_rsvd_20(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, IntMsk1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<20,1,0,IntMsk1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_msk1_rsvd_31_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                IntMsk1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    IntMsk1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntMsk1 {
            #[inline(always)]
            fn default() -> IntMsk1 {
                <crate::RegValueT<IntMsk1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyCal_SPEC;
        impl crate::sealed::RegSpec for PhyCal_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls the skew calibration of D-PHY."]
        pub type PhyCal = crate::RegValueT<PhyCal_SPEC>;

        impl PhyCal {
            #[doc = "High-speed skew calibration is started when txskewcalhs is set high (assuming that PHY is in Stop state)."]
            #[inline(always)]
            pub fn phy_cal_txskewcalhs(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PhyCal_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PhyCal_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_cal_rsvd_31_1(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7fffffff,
                1,
                0,
                u32,
                u32,
                PhyCal_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyCal_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyCal {
            #[inline(always)]
            fn default() -> PhyCal {
                <crate::RegValueT<PhyCal_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntForce0_SPEC;
        impl crate::sealed::RegSpec for IntForce0_SPEC {
            type DataType = u32;
        }

        #[doc = "Forces interrupt that affect the INT_ST0 register."]
        pub type IntForce0 = crate::RegValueT<IntForce0_SPEC>;

        impl IntForce0 {
            #[doc = "Force ack_with_err_0"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_1"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_2"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_3"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_4"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_4(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_5"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_5(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_6"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_6(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_7"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_7(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_8"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_8(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_9"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_9(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_10"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_10(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_11"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_11(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_12"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_12(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_13"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_13(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_14"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_14(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ack_with_err_15"]
            #[inline(always)]
            pub fn int_force0_force_ack_with_err_15(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dphy_errors_0"]
            #[inline(always)]
            pub fn int_force0_force_dphy_errors_0(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dphy_errors_1"]
            #[inline(always)]
            pub fn int_force0_force_dphy_errors_1(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dphy_errors_2"]
            #[inline(always)]
            pub fn int_force0_force_dphy_errors_2(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dphy_errors_3"]
            #[inline(always)]
            pub fn int_force0_force_dphy_errors_3(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dphy_errors_4"]
            #[inline(always)]
            pub fn int_force0_force_dphy_errors_4(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, IntForce0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,IntForce0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_force0_rsvd_31_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                IntForce0_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    IntForce0_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntForce0 {
            #[inline(always)]
            fn default() -> IntForce0 {
                <crate::RegValueT<IntForce0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntForce1_SPEC;
        impl crate::sealed::RegSpec for IntForce1_SPEC {
            type DataType = u32;
        }

        #[doc = "Forces interrupts that affect the INT_ST1 register."]
        pub type IntForce1 = crate::RegValueT<IntForce1_SPEC>;

        impl IntForce1 {
            #[doc = "Force to_hs_tx"]
            #[inline(always)]
            pub fn int_force1_force_to_hs_tx(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force to_lp_rx"]
            #[inline(always)]
            pub fn int_force1_force_to_lp_rx(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ecc_single_err"]
            #[inline(always)]
            pub fn int_force1_force_ecc_single_err(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force ecc_multpl_err"]
            #[inline(always)]
            pub fn int_force1_force_ecc_multpl_err(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force crc_err"]
            #[inline(always)]
            pub fn int_force1_force_crc_err(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force pkt_size_err"]
            #[inline(always)]
            pub fn int_force1_force_pkt_size_err(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force eopt_err"]
            #[inline(always)]
            pub fn int_force1_force_eopt_err(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dpi_pld_wr_err"]
            #[inline(always)]
            pub fn int_force1_force_dpi_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force gen_cmd_wr_err"]
            #[inline(always)]
            pub fn int_force1_force_gen_cmd_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force gen_pld_wr_err"]
            #[inline(always)]
            pub fn int_force1_force_gen_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force gen_pld_send_err"]
            #[inline(always)]
            pub fn int_force1_force_gen_pld_send_err(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force gen_pld_rd_err"]
            #[inline(always)]
            pub fn int_force1_force_gen_pld_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force gen_pld_recev_err"]
            #[inline(always)]
            pub fn int_force1_force_gen_pld_recev_err(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dbi_cmd_wr_err."]
            #[inline(always)]
            pub fn int_force1_force_dbi_cmd_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dbi_pld_wr_err."]
            #[inline(always)]
            pub fn int_force1_force_dbi_pld_wr_err(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dbi_pld_rd_err."]
            #[inline(always)]
            pub fn int_force1_force_dbi_pld_rd_err(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dbi_pld_recv_err."]
            #[inline(always)]
            pub fn int_force1_force_dbi_pld_recv_err(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Force dbi_ilegal_comm_err."]
            #[inline(always)]
            pub fn int_force1_force_dbi_ilegal_comm_err(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_force1_rsvd_18(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, IntForce1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<18,1,0,IntForce1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Force for dpi_buff_pld_under."]
            #[inline(always)]
            pub fn int_force1_force_dpi_buff_pld_under(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, IntForce1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,IntForce1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_force1_rsvd_20(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, IntForce1_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<20,1,0,IntForce1_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn int_force1_rsvd_31_21(
                self,
            ) -> crate::common::RegisterField<
                21,
                0x7ff,
                1,
                0,
                u16,
                u16,
                IntForce1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    21,
                    0x7ff,
                    1,
                    0,
                    u16,
                    u16,
                    IntForce1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntForce1 {
            #[inline(always)]
            fn default() -> IntForce1 {
                <crate::RegValueT<IntForce1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DscParameter_SPEC;
        impl crate::sealed::RegSpec for DscParameter_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures Display Stream Compression."]
        pub type DscParameter = crate::RegValueT<DscParameter_SPEC>;

        impl DscParameter {
            #[doc = "When set to 1, this bit enables the compression mode."]
            #[inline(always)]
            pub fn dsc_parameter_compression_mode(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DscParameter_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DscParameter_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dsc_parameter_rsvd_7_1(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7f,
                1,
                0,
                u8,
                u8,
                DscParameter_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    DscParameter_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates the algorithm identifier:"]
            #[inline(always)]
            pub fn dsc_parameter_compress_algo(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x3,
                1,
                0,
                dsc_parameter::DscParameterCompressAlgo,
                dsc_parameter::DscParameterCompressAlgo,
                DscParameter_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x3,
                    1,
                    0,
                    dsc_parameter::DscParameterCompressAlgo,
                    dsc_parameter::DscParameterCompressAlgo,
                    DscParameter_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dsc_parameter_rsvd_15_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3f,
                1,
                0,
                u8,
                u8,
                DscParameter_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3f,
                    1,
                    0,
                    u8,
                    u8,
                    DscParameter_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field indicates the  PPS selector:"]
            #[inline(always)]
            pub fn dsc_parameter_pps_sel(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                dsc_parameter::DscParameterPpsSel,
                dsc_parameter::DscParameterPpsSel,
                DscParameter_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    dsc_parameter::DscParameterPpsSel,
                    dsc_parameter::DscParameterPpsSel,
                    DscParameter_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dsc_parameter_rsvd_31_18(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3fff,
                1,
                0,
                u16,
                u16,
                DscParameter_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    DscParameter_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DscParameter {
            #[inline(always)]
            fn default() -> DscParameter {
                <crate::RegValueT<DscParameter_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod dsc_parameter {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DscParameterCompressAlgo_SPEC;
            pub type DscParameterCompressAlgo =
                crate::EnumBitfieldStruct<u8, DscParameterCompressAlgo_SPEC>;
            impl DscParameterCompressAlgo {
                #[doc = "(none)"]
                pub const ALGO_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const ALGO_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const ALGO_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const ALGO_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DscParameterPpsSel_SPEC;
            pub type DscParameterPpsSel = crate::EnumBitfieldStruct<u8, DscParameterPpsSel_SPEC>;
            impl DscParameterPpsSel {
                #[doc = "(none)"]
                pub const PPSSEL_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const PPSSEL_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const PPSSEL_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const PPSSEL_3: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PhyTmrRdCfg_SPEC;
        impl crate::sealed::RegSpec for PhyTmrRdCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Configures times related to PHY to perform some operations in lane byte clock cycles."]
        pub type PhyTmrRdCfg = crate::RegValueT<PhyTmrRdCfg_SPEC>;

        impl PhyTmrRdCfg {
            #[doc = "This field configures the maximum time required to perform a read command in lane byte clock cycles. This register can only be modified when no read command is in progress."]
            #[inline(always)]
            pub fn phy_tmr_rd_cfg_max_rd_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7fff,
                1,
                0,
                u16,
                u16,
                PhyTmrRdCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    PhyTmrRdCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn phy_tmr_rd_cfg_rsvd_31_15(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1ffff,
                1,
                0,
                u32,
                u32,
                PhyTmrRdCfg_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1ffff,
                    1,
                    0,
                    u32,
                    u32,
                    PhyTmrRdCfg_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PhyTmrRdCfg {
            #[inline(always)]
            fn default() -> PhyTmrRdCfg {
                <crate::RegValueT<PhyTmrRdCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidShadowCtrl_SPEC;
        impl crate::sealed::RegSpec for VidShadowCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls dpi shadow feature"]
        pub type VidShadowCtrl = crate::RegValueT<VidShadowCtrl_SPEC>;

        impl VidShadowCtrl {
            #[doc = "When set to 1, DPI receives the active configuration from the auxiliary registers. When the feature is set at the same time than vid_shadow_req the auxiliary registers are automatically updated."]
            #[inline(always)]
            pub fn vid_shadow_ctrl_vid_shadow_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, VidShadowCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,VidShadowCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_shadow_ctrl_rsvd_7_1(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x7f,
                1,
                0,
                u8,
                u8,
                VidShadowCtrl_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    1,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    VidShadowCtrl_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When set to 1, this bit request that the dpi registers from regbank are copied to the auxiliary registers. When the request is completed this bit is auto clear."]
            #[inline(always)]
            pub fn vid_shadow_ctrl_vid_shadow_req(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, VidShadowCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,VidShadowCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_shadow_ctrl_rsvd_15_9(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x7f,
                1,
                0,
                u8,
                u8,
                VidShadowCtrl_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    9,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    VidShadowCtrl_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When set to 1, the video request is done by external pin. In this mode vid_shadow_req is ignored."]
            #[inline(always)]
            pub fn vid_shadow_ctrl_vid_shadow_pin_req(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, VidShadowCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,VidShadowCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_shadow_ctrl_rsvd_31_17(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x7fff,
                1,
                0,
                u16,
                u16,
                VidShadowCtrl_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    17,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidShadowCtrl_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidShadowCtrl {
            #[inline(always)]
            fn default() -> VidShadowCtrl {
                <crate::RegValueT<VidShadowCtrl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiVcidAct_SPEC;
        impl crate::sealed::RegSpec for DpiVcidAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for DPI_VCID."]
        pub type DpiVcidAct = crate::RegValueT<DpiVcidAct_SPEC>;

        impl DpiVcidAct {
            #[doc = "This field specifies the DPI virtual channel id that is indexed to the Video mode packets."]
            #[inline(always)]
            pub fn dpi_vcid_act_dpi_vcid(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DpiVcidAct_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    DpiVcidAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_vcid_act_rsvd_31_2(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                DpiVcidAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    DpiVcidAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiVcidAct {
            #[inline(always)]
            fn default() -> DpiVcidAct {
                <crate::RegValueT<DpiVcidAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiColorCodingAct_SPEC;
        impl crate::sealed::RegSpec for DpiColorCodingAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for DPI_COLOR_CODING."]
        pub type DpiColorCodingAct = crate::RegValueT<DpiColorCodingAct_SPEC>;

        impl DpiColorCodingAct {
            #[doc = "This field configures the DPI color for Video Mode/eDPI Command Mode coding as follows:"]
            #[inline(always)]
            pub fn dpi_color_coding_act_dpi_color_coding(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                dpi_color_coding_act::DpiColorCodingActDpiColorCoding,
                dpi_color_coding_act::DpiColorCodingActDpiColorCoding,
                DpiColorCodingAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    dpi_color_coding_act::DpiColorCodingActDpiColorCoding,
                    dpi_color_coding_act::DpiColorCodingActDpiColorCoding,
                    DpiColorCodingAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_color_coding_act_rsvd_7_4(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                DpiColorCodingAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    DpiColorCodingAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When 1, this bit activates loosely packed variant to 18-bit configurations."]
            #[inline(always)]
            pub fn dpi_color_coding_act_loosely18_en(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, DpiColorCodingAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,DpiColorCodingAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_color_coding_act_rsvd_31_9(
                self,
            ) -> crate::common::RegisterField<
                9,
                0x7fffff,
                1,
                0,
                u32,
                u32,
                DpiColorCodingAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    9,
                    0x7fffff,
                    1,
                    0,
                    u32,
                    u32,
                    DpiColorCodingAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiColorCodingAct {
            #[inline(always)]
            fn default() -> DpiColorCodingAct {
                <crate::RegValueT<DpiColorCodingAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod dpi_color_coding_act {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DpiColorCodingActDpiColorCoding_SPEC;
            pub type DpiColorCodingActDpiColorCoding =
                crate::EnumBitfieldStruct<u8, DpiColorCodingActDpiColorCoding_SPEC>;
            impl DpiColorCodingActDpiColorCoding {
                #[doc = "(none)"]
                pub const CC_00: Self = Self::new(0);

                #[doc = "(none)"]
                pub const CC_01: Self = Self::new(1);

                #[doc = "(none)"]
                pub const CC_02: Self = Self::new(2);

                #[doc = "(none)"]
                pub const CC_03: Self = Self::new(3);

                #[doc = "(none)"]
                pub const CC_04: Self = Self::new(4);

                #[doc = "(none)"]
                pub const CC_05: Self = Self::new(5);

                #[doc = "(none)"]
                pub const CC_06: Self = Self::new(6);

                #[doc = "(none)"]
                pub const CC_07: Self = Self::new(7);

                #[doc = "(none)"]
                pub const CC_08: Self = Self::new(8);

                #[doc = "(none)"]
                pub const CC_09: Self = Self::new(9);

                #[doc = "(none)"]
                pub const CC_10: Self = Self::new(10);

                #[doc = "(none)"]
                pub const CC_11: Self = Self::new(11);

                #[doc = "(none)"]
                pub const CC_12: Self = Self::new(12);

                #[doc = "(none)"]
                pub const CC_13: Self = Self::new(13);

                #[doc = "(none)"]
                pub const CC_14: Self = Self::new(14);

                #[doc = "(none)"]
                pub const CC_15: Self = Self::new(15);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DpiLpCmdTimAct_SPEC;
        impl crate::sealed::RegSpec for DpiLpCmdTimAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for DPI_LP_CMD_TIM."]
        pub type DpiLpCmdTimAct = crate::RegValueT<DpiLpCmdTimAct_SPEC>;

        impl DpiLpCmdTimAct {
            #[doc = "This field is used for the transmission of commands in low-power mode. It specifies the size, in bytes, of the largest packet that can fit in a line during the VACT region."]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_act_invact_lpcmd_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTimAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTimAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_act_rsvd_15_8(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTimAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTimAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field is used for the transmission of commands in low-power mode. It specifies the size, in bytes, of the largest packet that can fit in a line during the VSA, VBP, and VFP regions."]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_act_outvact_lpcmd_time(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTimAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTimAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dpi_lp_cmd_tim_act_rsvd_31_24(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                DpiLpCmdTimAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    DpiLpCmdTimAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DpiLpCmdTimAct {
            #[inline(always)]
            fn default() -> DpiLpCmdTimAct {
                <crate::RegValueT<DpiLpCmdTimAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidModeCfgAct_SPEC;
        impl crate::sealed::RegSpec for VidModeCfgAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_MODE_CFG."]
        pub type VidModeCfgAct = crate::RegValueT<VidModeCfgAct_SPEC>;

        impl VidModeCfgAct {
            #[doc = "This field specifies the video mode transmission type as follows:"]
            #[inline(always)]
            pub fn vid_mode_cfg_act_vid_mode_type(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                vid_mode_cfg_act::VidModeCfgActVidModeType,
                vid_mode_cfg_act::VidModeCfgActVidModeType,
                VidModeCfgAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    vid_mode_cfg_act::VidModeCfgActVidModeType,
                    vid_mode_cfg_act::VidModeCfgActVidModeType,
                    VidModeCfgAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When 1, this bit enables the return to low-power inside the VSA period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_vsa_en(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the return to low-power inside the VBP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_vbp_en(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the return to low-power inside the VFP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_vfp_en(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the return to low-power inside the VACT period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_vact_en(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the return to low-power inside the HBP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_hbp_en(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the return to low-power inside the HFP period when timing allows."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_hfp_en(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the request for an acknowledge response at the end of a frame."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_frame_bta_ack_en(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When 1, this bit enables the command transmission only in low-power mode."]
            #[inline(always)]
            pub fn vid_mode_cfg_act_lp_cmd_en(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, VidModeCfgAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,VidModeCfgAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_mode_cfg_act_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidModeCfgAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidModeCfgAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidModeCfgAct {
            #[inline(always)]
            fn default() -> VidModeCfgAct {
                <crate::RegValueT<VidModeCfgAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod vid_mode_cfg_act {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct VidModeCfgActVidModeType_SPEC;
            pub type VidModeCfgActVidModeType =
                crate::EnumBitfieldStruct<u8, VidModeCfgActVidModeType_SPEC>;
            impl VidModeCfgActVidModeType {
                #[doc = "(none)"]
                pub const VIDMODE_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const VIDMODE_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const VIDMODE_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const VIDMODE_3: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidPktSizeAct_SPEC;
        impl crate::sealed::RegSpec for VidPktSizeAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_PKT_SIZE."]
        pub type VidPktSizeAct = crate::RegValueT<VidPktSizeAct_SPEC>;

        impl VidPktSizeAct {
            #[doc = "This field specifies the number of pixels in a single video packet. For 18-bit not loosely packed this number must be a multiple of 4 and YCbCr Data Types, it must be a multiple of 2, as described in DSI specification."]
            #[inline(always)]
            pub fn vid_pkt_size_act_vid_pkt_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3fff,
                1,
                0,
                u16,
                u16,
                VidPktSizeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidPktSizeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_size_act_rsvd_31_14(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x3ffff,
                1,
                0,
                u32,
                u32,
                VidPktSizeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    14,
                    0x3ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidPktSizeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidPktSizeAct {
            #[inline(always)]
            fn default() -> VidPktSizeAct {
                <crate::RegValueT<VidPktSizeAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidNumChunksAct_SPEC;
        impl crate::sealed::RegSpec for VidNumChunksAct_SPEC {
            type DataType = u32;
        }

        #[doc = "This register holds the value that controller is using for VID_NUM_CHUNKS."]
        pub type VidNumChunksAct = crate::RegValueT<VidNumChunksAct_SPEC>;

        impl VidNumChunksAct {
            #[doc = "This register specifies the number of chunks to be transmitted during a Line period (a chunk is pair made of a video packet and a null packet). If set to 0 or 1, video line is still transmitted in a single packet. If set to 1 that packet is part of a chunk, meaning that a null packet follows it (if vid_null_size>0). Otherwise, multiple chunks are used to transmit each video line."]
            #[inline(always)]
            pub fn vid_num_chunks_act_vid_num_chunks(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                VidNumChunksAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidNumChunksAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_num_chunks_act_rsvd_31_13(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                VidNumChunksAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidNumChunksAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidNumChunksAct {
            #[inline(always)]
            fn default() -> VidNumChunksAct {
                <crate::RegValueT<VidNumChunksAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidNullSizeAct_SPEC;
        impl crate::sealed::RegSpec for VidNullSizeAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_NULL_SIZE."]
        pub type VidNullSizeAct = crate::RegValueT<VidNullSizeAct_SPEC>;

        impl VidNullSizeAct {
            #[doc = "This register specifies the number of bytes inside a null packet. Setting to 0 disables null packets."]
            #[inline(always)]
            pub fn vid_null_size_act_vid_null_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fff,
                1,
                0,
                u16,
                u16,
                VidNullSizeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidNullSizeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_null_size_act_rsvd_31_13(
                self,
            ) -> crate::common::RegisterField<
                13,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                VidNullSizeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    13,
                    0x7ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidNullSizeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidNullSizeAct {
            #[inline(always)]
            fn default() -> VidNullSizeAct {
                <crate::RegValueT<VidNullSizeAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidHsaTimeAct_SPEC;
        impl crate::sealed::RegSpec for VidHsaTimeAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_HSA_TIME."]
        pub type VidHsaTimeAct = crate::RegValueT<VidHsaTimeAct_SPEC>;

        impl VidHsaTimeAct {
            #[doc = "This field specifies the Horizontal Synchronism Active period in lane byte clock cycles."]
            #[inline(always)]
            pub fn vid_hsa_time_act_vid_hsa_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                VidHsaTimeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    VidHsaTimeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_hsa_time_act_rsvd_31_12(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xfffff,
                1,
                0,
                u32,
                u32,
                VidHsaTimeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    12,
                    0xfffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidHsaTimeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidHsaTimeAct {
            #[inline(always)]
            fn default() -> VidHsaTimeAct {
                <crate::RegValueT<VidHsaTimeAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidHbpTimeAct_SPEC;
        impl crate::sealed::RegSpec for VidHbpTimeAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_HBP_TIME."]
        pub type VidHbpTimeAct = crate::RegValueT<VidHbpTimeAct_SPEC>;

        impl VidHbpTimeAct {
            #[doc = "This field specifies the Horizontal Back Porch period in lane byte clock cycles."]
            #[inline(always)]
            pub fn vid_hbp_time_act_vid_hbp_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                VidHbpTimeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    VidHbpTimeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_hbp_time_act_rsvd_31_12(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xfffff,
                1,
                0,
                u32,
                u32,
                VidHbpTimeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    12,
                    0xfffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidHbpTimeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidHbpTimeAct {
            #[inline(always)]
            fn default() -> VidHbpTimeAct {
                <crate::RegValueT<VidHbpTimeAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidHlineTimeAct_SPEC;
        impl crate::sealed::RegSpec for VidHlineTimeAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_HLINE_TIME."]
        pub type VidHlineTimeAct = crate::RegValueT<VidHlineTimeAct_SPEC>;

        impl VidHlineTimeAct {
            #[doc = "This field specifies the size of the total line time (HSA+HBP+HACT+HFP) counted in lane byte clock cycles."]
            #[inline(always)]
            pub fn vid_hline_time_act_vid_hline_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7fff,
                1,
                0,
                u16,
                u16,
                VidHlineTimeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidHlineTimeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_hline_time_act_rsvd_31_15(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1ffff,
                1,
                0,
                u32,
                u32,
                VidHlineTimeAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidHlineTimeAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidHlineTimeAct {
            #[inline(always)]
            fn default() -> VidHlineTimeAct {
                <crate::RegValueT<VidHlineTimeAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVsaLinesAct_SPEC;
        impl crate::sealed::RegSpec for VidVsaLinesAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_VSA_LINES."]
        pub type VidVsaLinesAct = crate::RegValueT<VidVsaLinesAct_SPEC>;

        impl VidVsaLinesAct {
            #[doc = "This field specifies the Vertical Synchronism Active period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vsa_lines_act_vsa_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                VidVsaLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVsaLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vsa_lines_act_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidVsaLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVsaLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVsaLinesAct {
            #[inline(always)]
            fn default() -> VidVsaLinesAct {
                <crate::RegValueT<VidVsaLinesAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVbpLinesAct_SPEC;
        impl crate::sealed::RegSpec for VidVbpLinesAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_VBP_LINES."]
        pub type VidVbpLinesAct = crate::RegValueT<VidVbpLinesAct_SPEC>;

        impl VidVbpLinesAct {
            #[doc = "This field specifies the Vertical Back Porch period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vbp_lines_act_vbp_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                VidVbpLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVbpLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vbp_lines_act_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidVbpLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVbpLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVbpLinesAct {
            #[inline(always)]
            fn default() -> VidVbpLinesAct {
                <crate::RegValueT<VidVbpLinesAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVfpLinesAct_SPEC;
        impl crate::sealed::RegSpec for VidVfpLinesAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_VFP_LINES."]
        pub type VidVfpLinesAct = crate::RegValueT<VidVfpLinesAct_SPEC>;

        impl VidVfpLinesAct {
            #[doc = "This field specifies the Vertical Front Porch period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vfp_lines_act_vfp_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                VidVfpLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVfpLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vfp_lines_act_rsvd_31_10(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3fffff,
                1,
                0,
                u32,
                u32,
                VidVfpLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3fffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVfpLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVfpLinesAct {
            #[inline(always)]
            fn default() -> VidVfpLinesAct {
                <crate::RegValueT<VidVfpLinesAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidVactiveLinesAct_SPEC;
        impl crate::sealed::RegSpec for VidVactiveLinesAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for VID_VACTIVE_LINES."]
        pub type VidVactiveLinesAct = crate::RegValueT<VidVactiveLinesAct_SPEC>;

        impl VidVactiveLinesAct {
            #[doc = "This field specifies the Vertical Active period measured in number of horizontal lines."]
            #[inline(always)]
            pub fn vid_vactive_lines_act_v_active_lines(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3fff,
                1,
                0,
                u16,
                u16,
                VidVactiveLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    VidVactiveLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_vactive_lines_act_rsvd_31_14(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x3ffff,
                1,
                0,
                u32,
                u32,
                VidVactiveLinesAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    14,
                    0x3ffff,
                    1,
                    0,
                    u32,
                    u32,
                    VidVactiveLinesAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidVactiveLinesAct {
            #[inline(always)]
            fn default() -> VidVactiveLinesAct {
                <crate::RegValueT<VidVactiveLinesAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VidPktStatus_SPEC;
        impl crate::sealed::RegSpec for VidPktStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Contains information about the status of FIFOs related to DPI and eDPI interfaces."]
        pub type VidPktStatus = crate::RegValueT<VidPktStatus_SPEC>;

        impl VidPktStatus {
            #[doc = "This bit indicates the empty status of write command FIFO for video Mode. This bit is set to 0 for command Mode."]
            #[inline(always)]
            pub fn vid_pkt_status_dpi_cmd_w_empty(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of write command FIFO for video Mode. This bit is set to 0 for command Mode."]
            #[inline(always)]
            pub fn vid_pkt_status_dpi_cmd_w_full(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the empty status of write payload FIFO for video Mode. This bit is set to 0 for command Mode."]
            #[inline(always)]
            pub fn vid_pkt_status_dpi_pld_w_empty(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of write payload FIFO for video Mode. This bit is set to 0 for command Mode."]
            #[inline(always)]
            pub fn vid_pkt_status_dpi_pld_w_full(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_4(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_5(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_6(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_7(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_15_8(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                VidPktStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    VidPktStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This bit indicates the empty status of the payload internal buffer for video Mode. This bit is set to 0 for command Mode."]
            #[inline(always)]
            pub fn vid_pkt_status_dpi_buff_pld_empty(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates the full status of the payload internal buffer for video Mode. This bit is set to 0 for command Mode."]
            #[inline(always)]
            pub fn vid_pkt_status_dpi_buff_pld_full(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<17,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_19_18(
                self,
            ) -> crate::common::RegisterField<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                VidPktStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    VidPktStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_20(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<20,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_21(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<21,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_22(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<22,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_23(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, VidPktStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<23,1,0,VidPktStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn vid_pkt_status_rsvd_31_24(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                VidPktStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    VidPktStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for VidPktStatus {
            #[inline(always)]
            fn default() -> VidPktStatus {
                <crate::RegValueT<VidPktStatus_SPEC> as RegisterValue<_>>::new(65541)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Sdf3DAct_SPEC;
        impl crate::sealed::RegSpec for Sdf3DAct_SPEC {
            type DataType = u32;
        }

        #[doc = "Holds the value that controller is using for SDF_3D."]
        pub type Sdf3DAct = crate::RegValueT<Sdf3DAct_SPEC>;

        impl Sdf3DAct {
            #[doc = "This field specifies 3D Mode On/Off and Display Orientation:"]
            #[inline(always)]
            pub fn sdf_3d_act_mode_3d(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                sdf_3d_act::Sdf3DActMode3D,
                sdf_3d_act::Sdf3DActMode3D,
                Sdf3DAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    sdf_3d_act::Sdf3DActMode3D,
                    sdf_3d_act::Sdf3DActMode3D,
                    Sdf3DAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field specifies 3D Image Format:"]
            #[inline(always)]
            pub fn sdf_3d_act_format_3d(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3,
                1,
                0,
                sdf_3d_act::Sdf3DActFormat3D,
                sdf_3d_act::Sdf3DActFormat3D,
                Sdf3DAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3,
                    1,
                    0,
                    sdf_3d_act::Sdf3DActFormat3D,
                    sdf_3d_act::Sdf3DActFormat3D,
                    Sdf3DAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This field specifies whether there is a second VSYNC pulse between Left and Right Images, when 3D Image Format is Frame-based:"]
            #[inline(always)]
            pub fn sdf_3d_act_second_vsync(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x1,
                1,
                0,
                sdf_3d_act::Sdf3DActSecondVsync,
                sdf_3d_act::Sdf3DActSecondVsync,
                Sdf3DAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    4,
                    0x1,
                    1,
                    0,
                    sdf_3d_act::Sdf3DActSecondVsync,
                    sdf_3d_act::Sdf3DActSecondVsync,
                    Sdf3DAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "This bit specifies the left/right order:"]
            #[inline(always)]
            pub fn sdf_3d_act_right_first(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                sdf_3d_act::Sdf3DActRightFirst,
                sdf_3d_act::Sdf3DActRightFirst,
                Sdf3DAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    sdf_3d_act::Sdf3DActRightFirst,
                    sdf_3d_act::Sdf3DActRightFirst,
                    Sdf3DAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn sdf_3d_act_rsvd_15_6(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3ff,
                1,
                0,
                u16,
                u16,
                Sdf3DAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    Sdf3DAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "When set, causes the next VSS packet to include 3D control payload in every VSS packet."]
            #[inline(always)]
            pub fn sdf_3d_act_send_3d_cfg(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Sdf3DAct_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<16,1,0,Sdf3DAct_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn sdf_3d_act_rsvd_31_17(
                self,
            ) -> crate::common::RegisterField<
                17,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Sdf3DAct_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    17,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Sdf3DAct_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Sdf3DAct {
            #[inline(always)]
            fn default() -> Sdf3DAct {
                <crate::RegValueT<Sdf3DAct_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod sdf_3d_act {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DActMode3D_SPEC;
            pub type Sdf3DActMode3D = crate::EnumBitfieldStruct<u8, Sdf3DActMode3D_SPEC>;
            impl Sdf3DActMode3D {
                #[doc = "(none)"]
                pub const MODE_0: Self = Self::new(0);

                #[doc = "(none)"]
                pub const MODE_1: Self = Self::new(1);

                #[doc = "(none)"]
                pub const MODE_2: Self = Self::new(2);

                #[doc = "(none)"]
                pub const MODE_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DActFormat3D_SPEC;
            pub type Sdf3DActFormat3D = crate::EnumBitfieldStruct<u8, Sdf3DActFormat3D_SPEC>;
            impl Sdf3DActFormat3D {
                #[doc = "(none)"]
                pub const FRAME: Self = Self::new(1);

                #[doc = "(none)"]
                pub const LINE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const PIXEL: Self = Self::new(2);

                #[doc = "(none)"]
                pub const RSVD: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DActSecondVsync_SPEC;
            pub type Sdf3DActSecondVsync = crate::EnumBitfieldStruct<u8, Sdf3DActSecondVsync_SPEC>;
            impl Sdf3DActSecondVsync {
                #[doc = "(none)"]
                pub const NOSYNCPULSE: Self = Self::new(0);

                #[doc = "(none)"]
                pub const SYNCPULSE: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sdf3DActRightFirst_SPEC;
            pub type Sdf3DActRightFirst = crate::EnumBitfieldStruct<u8, Sdf3DActRightFirst_SPEC>;
            impl Sdf3DActRightFirst {
                #[doc = "(none)"]
                pub const LEFTFIRST: Self = Self::new(0);

                #[doc = "(none)"]
                pub const RIGHTFIRST: Self = Self::new(1);
            }
        }
    }
}
