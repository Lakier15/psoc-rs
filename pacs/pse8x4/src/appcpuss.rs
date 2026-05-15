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
#[doc = r"APPCPUSS registers"]
unsafe impl ::core::marker::Send for super::Appcpuss {}
unsafe impl ::core::marker::Sync for super::Appcpuss {}
impl super::Appcpuss {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Identity"]
    #[inline(always)]
    pub const fn identity(
        &self,
    ) -> &'static crate::common::Reg<self::Identity_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Identity_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Product identifier and version (same as CoreSight RomTables)"]
    #[inline(always)]
    pub const fn product_id(
        &self,
    ) -> &'static crate::common::Reg<self::ProductId_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ProductId_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Debug port status"]
    #[inline(always)]
    pub const fn dp_status(
        &self,
    ) -> &'static crate::common::Reg<self::DpStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DpStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Buffer control"]
    #[inline(always)]
    pub const fn buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::BuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Infrastructure Control"]
    #[inline(always)]
    pub const fn infra_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::InfraCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::InfraCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Secure SysTick timer control"]
    #[inline(always)]
    pub const fn systick_s_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::SystickSCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SystickSCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "Non Secure SysTick timer control"]
    #[inline(always)]
    pub const fn systick_ns_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::SystickNsCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SystickNsCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(288usize),
            )
        }
    }

    #[doc = "Master security controller Interrupt"]
    #[inline(always)]
    pub const fn intr_msc(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMsc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMsc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Master security controller Interrupt mask"]
    #[inline(always)]
    pub const fn intr_mask_msc(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMaskMsc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMaskMsc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "Master security controller Interrupt masked"]
    #[inline(always)]
    pub const fn intr_masked_msc(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMaskedMsc_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMaskedMsc_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(524usize),
            )
        }
    }

    #[doc = "AHB to AXI Bridge Interrupt"]
    #[inline(always)]
    pub const fn intr_ahb2axi(
        &self,
    ) -> &'static crate::common::Reg<self::IntrAhb2Axi_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrAhb2Axi_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(768usize),
            )
        }
    }

    #[doc = "AHB to AXI Bridge Interrupt set"]
    #[inline(always)]
    pub const fn intr_set_ahb2axi(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSetAhb2Axi_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSetAhb2Axi_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(772usize),
            )
        }
    }

    #[doc = "AHB to AXI Bridge Interrupt mask"]
    #[inline(always)]
    pub const fn intr_mask_ahb2axi(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMaskAhb2Axi_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMaskAhb2Axi_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(776usize),
            )
        }
    }

    #[doc = "AHB to AXI Bridge Interrupt masked"]
    #[inline(always)]
    pub const fn intr_masked_ahb2axi(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMaskedAhb2Axi_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMaskedAhb2Axi_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(780usize),
            )
        }
    }

    #[doc = "Access port control"]
    #[inline(always)]
    pub const fn ap_ctl(&self) -> &'static crate::common::Reg<self::ApCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ApCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Identity_SPEC;
impl crate::sealed::RegSpec for Identity_SPEC {
    type DataType = u32;
}

#[doc = "Identity"]
pub type Identity = crate::RegValueT<Identity_SPEC>;

impl Identity {
    #[doc = "This field specifies the privileged setting (\'0\': user mode; \'1\': privileged mode) of the transfer that reads the register."]
    #[inline(always)]
    pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Identity_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Identity_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "This field specifies the security setting (\'0\': secure mode; \'1\': non-secure mode) of the transfer that reads the register."]
    #[inline(always)]
    pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Identity_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Identity_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "This field specifies the protection context of the transfer that reads the register."]
    #[inline(always)]
    pub fn pc(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Identity_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Identity_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This field specifies the bus master identifier of the transfer that reads the register."]
    #[inline(always)]
    pub fn ms(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Identity_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Identity_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Identity {
    #[inline(always)]
    fn default() -> Identity {
        <crate::RegValueT<Identity_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ProductId_SPEC;
impl crate::sealed::RegSpec for ProductId_SPEC {
    type DataType = u32;
}

#[doc = "Product identifier and version (same as CoreSight RomTables)"]
pub type ProductId = crate::RegValueT<ProductId_SPEC>;

impl ProductId {
    #[doc = "Family ID. Common ID for a product family."]
    #[inline(always)]
    pub fn family_id(
        self,
    ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, ProductId_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xfff,1,0,u16,u16,ProductId_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Major Revision, starts with 1, increments with all layer tape-out (implemented with metal ECO-able  tie-off)"]
    #[inline(always)]
    pub fn major_rev(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, ProductId_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,ProductId_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Minor Revision, starts with 1, increments with metal layer only tape-out (implemented with metal ECO-able  tie-off)"]
    #[inline(always)]
    pub fn minor_rev(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, ProductId_SPEC, crate::common::R> {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,ProductId_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ProductId {
    #[inline(always)]
    fn default() -> ProductId {
        <crate::RegValueT<ProductId_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DpStatus_SPEC;
impl crate::sealed::RegSpec for DpStatus_SPEC {
    type DataType = u32;
}

#[doc = "Debug port status"]
pub type DpStatus = crate::RegValueT<DpStatus_SPEC>;

impl DpStatus {
    #[doc = "Specifies if the SWJ debug port is connected; i.e. debug host interface is active:\n\'0\': Not connected/not active.\n\'1\': Connected/active."]
    #[inline(always)]
    pub fn swj_connected(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if SWJ debug is enabled, i.e. CDBGPWRUPACK is \'1\' and thus debug clocks are on:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn swj_debug_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if the JTAG interface is selected. \n\'0\': JTAG not selected.\n\'1\': JTAG selected."]
    #[inline(always)]
    pub fn swj_jtag_sel(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if the SWD interface is selected.\n\'0\': SWD not selected.\n\'1\': SWD selected."]
    #[inline(always)]
    pub fn swj_swd_sel(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for DpStatus {
    #[inline(always)]
    fn default() -> DpStatus {
        <crate::RegValueT<DpStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BuffCtl_SPEC;
impl crate::sealed::RegSpec for BuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "Buffer control"]
pub type BuffCtl = crate::RegValueT<BuffCtl_SPEC>;

impl BuffCtl {
    #[doc = "Specifies if write transfer can be buffered in the bus infrastructure bridges:\n\'0\': Write transfers are not buffered, independent of the transfer\'s bufferable attribute.\n\'1\': Write transfers can be buffered, if the transfer\'s bufferable attribute indicates that the transfer is a bufferable/posted write.\n\nThis bit controls buffering only for subsystems that interfaced using the AHB2AHB bridge, not for components utilised from ARM."]
    #[inline(always)]
    pub fn write_buff(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, BuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, BuffCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for BuffCtl {
    #[inline(always)]
    fn default() -> BuffCtl {
        <crate::RegValueT<BuffCtl_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct InfraCtl_SPEC;
impl crate::sealed::RegSpec for InfraCtl_SPEC {
    type DataType = u32;
}

#[doc = "Infrastructure Control"]
pub type InfraCtl = crate::RegValueT<InfraCtl_SPEC>;

impl InfraCtl {
    #[doc = "Force Infrastructure clock gating to be always ON.\n0: Disabled\n1: Enabled"]
    #[inline(always)]
    pub fn clock_force(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, InfraCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, InfraCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for InfraCtl {
    #[inline(always)]
    fn default() -> InfraCtl {
        <crate::RegValueT<InfraCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SystickSCtl_SPEC;
impl crate::sealed::RegSpec for SystickSCtl_SPEC {
    type DataType = u32;
}

#[doc = "Secure SysTick timer control"]
pub type SystickSCtl = crate::RegValueT<SystickSCtl_SPEC>;

impl SystickSCtl {
    #[doc = "Specifies the number of clock source cycles (minus 1) that make up 10 ms. E.g., for a 32,768 Hz reference clock, TENMS is 328 - 1 = 327."]
    #[inline(always)]
    pub fn tenms(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffff,
        1,
        0,
        u32,
        u32,
        SystickSCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            SystickSCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Specifies an external clock source:\n\'0\': The low frequency clock \'clk_lf\' is selected. The precision of this clock depends on whether the low frequency clock source is a SRSS internal RC oscillator (imprecise) or a device external crystal oscillator (precise).\n\'1\': The internal main oscillator (IMO) clock \'clk_imo\' is selected. The MXS40 platform uses a fixed frequency IMO clock.\no \'2\': The external crystal oscillator (ECO) clock \'clk_eco\' is selected.\n\'3\': The SRSS \'clk_timer\' is selected (\'clk_timer\' is a divided/gated version of \'clk_hf\' or \'clk_imo\').\n\nNote: If NOREF is \'1\', the CLOCK_SOURCE value is NOT used.\nNote: It is SW\'s responsibility to provide the correct NOREF, SKEW and TENMS field values for the selected clock source."]
    #[inline(always)]
    pub fn clock_source(
        self,
    ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, SystickSCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3,1,0,u8,u8,SystickSCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the precision of the clock source and if the TENMS field represents exactly 10 ms (clock source frequency is a multiple of 100 Hz). This affects the suitability of the SysTick timer as a SW real-time clock:\n\'0\': Precise.\n\'1\': Imprecise."]
    #[inline(always)]
    pub fn skew(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, SystickSCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,SystickSCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if an external clock source is provided:\n\'0\': An external clock source is provided. \n\'1\': An external clock source is NOT provided and only the CPU internal clock can be used as SysTick timer clock source."]
    #[inline(always)]
    pub fn noref(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SystickSCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SystickSCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SystickSCtl {
    #[inline(always)]
    fn default() -> SystickSCtl {
        <crate::RegValueT<SystickSCtl_SPEC> as RegisterValue<_>>::new(1073742151)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SystickNsCtl_SPEC;
impl crate::sealed::RegSpec for SystickNsCtl_SPEC {
    type DataType = u32;
}

#[doc = "Non Secure SysTick timer control"]
pub type SystickNsCtl = crate::RegValueT<SystickNsCtl_SPEC>;

impl SystickNsCtl {
    #[doc = "Specifies the number of clock source cycles (minus 1) that make up 10 ms. E.g., for a 32,768 Hz reference clock, TENMS is 328 - 1 = 327."]
    #[inline(always)]
    pub fn tenms(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffff,
        1,
        0,
        u32,
        u32,
        SystickNsCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            SystickNsCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Specifies an external clock source:\n\'0\': The low frequency clock \'clk_lf\' is selected. The precision of this clock depends on whether the low frequency clock source is a SRSS internal RC oscillator (imprecise) or a device external crystal oscillator (precise).\n\'1\': The internal main oscillator (IMO) clock \'clk_imo\' is selected. The MXS40 platform uses a fixed frequency IMO clock.\no \'2\': The external crystal oscillator (ECO) clock \'clk_eco\' is selected.\n\'3\': The SRSS \'clk_timer\' is selected (\'clk_timer\' is a divided/gated version of \'clk_hf\' or \'clk_imo\').\n\nNote: If NOREF is \'1\', the CLOCK_SOURCE value is NOT used.\nNote: It is SW\'s responsibility to provide the correct NOREF, SKEW and TENMS field values for the selected clock source."]
    #[inline(always)]
    pub fn clock_source(
        self,
    ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, SystickNsCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3,1,0,u8,u8,SystickNsCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the precision of the clock source and if the TENMS field represents exactly 10 ms (clock source frequency is a multiple of 100 Hz). This affects the suitability of the SysTick timer as a SW real-time clock:\n\'0\': Precise.\n\'1\': Imprecise."]
    #[inline(always)]
    pub fn skew(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, SystickNsCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,SystickNsCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if an external clock source is provided:\n\'0\': An external clock source is provided. \n\'1\': An external clock source is NOT provided and only the CPU internal clock can be used as SysTick timer clock source."]
    #[inline(always)]
    pub fn noref(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SystickNsCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SystickNsCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SystickNsCtl {
    #[inline(always)]
    fn default() -> SystickNsCtl {
        <crate::RegValueT<SystickNsCtl_SPEC> as RegisterValue<_>>::new(1073742151)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMsc_SPEC;
impl crate::sealed::RegSpec for IntrMsc_SPEC {
    type DataType = u32;
}

#[doc = "Master security controller Interrupt"]
pub type IntrMsc = crate::RegValueT<IntrMsc_SPEC>;

impl IntrMsc {
    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on APPCPUSS external SYS AHB5 bus master interface 0.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn sys_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on APPCPUSS external SYS AHB5 bus master interface 1.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn sys_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on AXI DMA controller 0 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn axidmac0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on AXI DMA controller 1 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn axidmac1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AXI master 0 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn axi_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AXI master 1 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn axi_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AXI master 2 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn axi_ms2_msc(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AXI master 3 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn axi_ms3_msc(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AHB master 0 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn exp_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AHB master 1 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn exp_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AHB master 2 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn exp_ms2_msc(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause field is activated (HW sets the field to \'1\') when there is a security violation on external AHB master 3 interface.\n\nSW writes a \'1\' to this field to clear the interrupt cause to \'0\'. The HW captures a new MSC interrupt only after clearing the interrupt cause."]
    #[inline(always)]
    pub fn exp_ms3_msc(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, IntrMsc_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrMsc {
    #[inline(always)]
    fn default() -> IntrMsc {
        <crate::RegValueT<IntrMsc_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMaskMsc_SPEC;
impl crate::sealed::RegSpec for IntrMaskMsc_SPEC {
    type DataType = u32;
}

#[doc = "Master security controller Interrupt mask"]
pub type IntrMaskMsc = crate::RegValueT<IntrMaskMsc_SPEC>;

impl IntrMaskMsc {
    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn sys_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn sys_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn axidmac0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn axidmac1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn axi_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn axi_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn axi_ms2_msc(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn axi_ms3_msc(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn exp_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn exp_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn exp_ms2_msc(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for the corresponding field in the APPCPUSS_INTR_MSC register."]
    #[inline(always)]
    pub fn exp_ms3_msc(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMaskMsc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,IntrMaskMsc_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMaskMsc {
    #[inline(always)]
    fn default() -> IntrMaskMsc {
        <crate::RegValueT<IntrMaskMsc_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMaskedMsc_SPEC;
impl crate::sealed::RegSpec for IntrMaskedMsc_SPEC {
    type DataType = u32;
}

#[doc = "Master security controller Interrupt masked"]
pub type IntrMaskedMsc = crate::RegValueT<IntrMaskedMsc_SPEC>;

impl IntrMaskedMsc {
    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn sys_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn sys_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn axidmac0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn axidmac1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn axi_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn axi_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn axi_ms2_msc(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn axi_ms3_msc(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn exp_ms0_msc(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn exp_ms1_msc(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn exp_ms2_msc(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding APPCPUSS_INTR_MSC and APPCPUSS_INTR_MASK_MSC bit fields."]
    #[inline(always)]
    pub fn exp_ms3_msc(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMaskedMsc_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntrMaskedMsc_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMaskedMsc {
    #[inline(always)]
    fn default() -> IntrMaskedMsc {
        <crate::RegValueT<IntrMaskedMsc_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrAhb2Axi_SPEC;
impl crate::sealed::RegSpec for IntrAhb2Axi_SPEC {
    type DataType = u32;
}

#[doc = "AHB to AXI Bridge Interrupt"]
pub type IntrAhb2Axi = crate::RegValueT<IntrAhb2Axi_SPEC>;

impl IntrAhb2Axi {
    #[doc = "Set to \'1\', when there is a buffered write error occurs in xhb500 ahb to axi bridge"]
    #[inline(always)]
    pub fn buff_write_err(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrAhb2Axi_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrAhb2Axi_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrAhb2Axi {
    #[inline(always)]
    fn default() -> IntrAhb2Axi {
        <crate::RegValueT<IntrAhb2Axi_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSetAhb2Axi_SPEC;
impl crate::sealed::RegSpec for IntrSetAhb2Axi_SPEC {
    type DataType = u32;
}

#[doc = "AHB to AXI Bridge Interrupt set"]
pub type IntrSetAhb2Axi = crate::RegValueT<IntrSetAhb2Axi_SPEC>;

impl IntrSetAhb2Axi {
    #[doc = "Write INTR_SET_AHB2AXI field with \'1\' to set corresponding INTR_AHB2AXI.BUFF_WRITE_ERR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn buff_write_err(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSetAhb2Axi_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrSetAhb2Axi_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSetAhb2Axi {
    #[inline(always)]
    fn default() -> IntrSetAhb2Axi {
        <crate::RegValueT<IntrSetAhb2Axi_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMaskAhb2Axi_SPEC;
impl crate::sealed::RegSpec for IntrMaskAhb2Axi_SPEC {
    type DataType = u32;
}

#[doc = "AHB to AXI Bridge Interrupt mask"]
pub type IntrMaskAhb2Axi = crate::RegValueT<IntrMaskAhb2Axi_SPEC>;

impl IntrMaskAhb2Axi {
    #[doc = "Mask for corresponding field in INTR_AHB2AXI register."]
    #[inline(always)]
    pub fn buff_write_err(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMaskAhb2Axi_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMaskAhb2Axi_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMaskAhb2Axi {
    #[inline(always)]
    fn default() -> IntrMaskAhb2Axi {
        <crate::RegValueT<IntrMaskAhb2Axi_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMaskedAhb2Axi_SPEC;
impl crate::sealed::RegSpec for IntrMaskedAhb2Axi_SPEC {
    type DataType = u32;
}

#[doc = "AHB to AXI Bridge Interrupt masked"]
pub type IntrMaskedAhb2Axi = crate::RegValueT<IntrMaskedAhb2Axi_SPEC>;

impl IntrMaskedAhb2Axi {
    #[doc = "Logical and of corresponding INTR_AHB2AXI and INTR_MASK_AHB2AXI fields."]
    #[inline(always)]
    pub fn buff_write_err(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMaskedAhb2Axi_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMaskedAhb2Axi_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMaskedAhb2Axi {
    #[inline(always)]
    fn default() -> IntrMaskedAhb2Axi {
        <crate::RegValueT<IntrMaskedAhb2Axi_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ApCtl_SPEC;
impl crate::sealed::RegSpec for ApCtl_SPEC {
    type DataType = u32;
}

#[doc = "Access port control"]
pub type ApCtl = crate::RegValueT<ApCtl_SPEC>;

impl ApCtl {
    #[doc = "Enables the CM55_0 AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn cm55_0_enable(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enables the CM55_1 AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn cm55_1_enable(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Invasive debug enable for CM55_0. \n\'0\': Disables all halt-mode and invasive debug features.\n\'1\': Enables invasive debug features."]
    #[inline(always)]
    pub fn cm55_0_dbg_enable(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Non-invasive debug enable for CM55_0. \n\'0\': Disables all trace and non-invasive debug features.\n\'1\': Enables all trace and non-invasive debug features."]
    #[inline(always)]
    pub fn cm55_0_nid_enable(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Secure invasive debug enable for CM55_0. \n\'0\': disables all halt mode and invasive debug features when the processor is in Secure state.\n\'1\': Enables all halt mode and invasive debug features when the processor is in Secure state."]
    #[inline(always)]
    pub fn cm55_0_spid_enable(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Secure non-invasive debug enable for CM55_0.\n\'0\': Disables non-invasive debug features when the processor is in Secure state.\n\'1\': Enables non-invasive debug features when the processor is in Secure state."]
    #[inline(always)]
    pub fn cm55_0_spnid_enable(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_DBG_ENABLE."]
    #[inline(always)]
    pub fn cm55_1_dbg_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_NID_ENABLE."]
    #[inline(always)]
    pub fn cm55_1_nid_enable(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_SPID_ENABLE."]
    #[inline(always)]
    pub fn cm55_1_spid_enable(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_SPNID_ENABLE."]
    #[inline(always)]
    pub fn cm55_1_spnid_enable(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enables the CM55_0 secure AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn cm55_0_secure_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enables the CM55_1 secure AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn cm55_1_secure_enable(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the CM55_0 AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when CM55_0_DISABLE is \'0\' and CM55_0_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_0_disable(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the CM55_1 AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when CM55_1_DISABLE is \'0\' and CM55_1_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_1_disable(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disable Invasive debug for CM55_0. \n\'1\': Disables all halt-mode and invasive debug features.\n\'0\': Enables invasive debug features.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The invasive debug is only enabled when CM55_0_DBG_DISABLE is \'0\' and CM55_0_DBG_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_0_dbg_disable(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disable Non-invasive debug for CM55_0. \n\'1\': Disables all trace and non-invasive debug features.\n\'0\': Enables all trace and non-invasive debug features.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The non-invasive debug is only enabled when CM55_0_NID_DISABLE is \'0\' and CM55_0_NID_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_0_nid_disable(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Secure invasive debug disable for CM55_0. \n\'1\': disables all halt mode and invasive debug features when the processor is in Secure state.\n\'0\': Enables all halt mode and invasive debug features when the processor is in Secure state.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The invasive debug in secure state is only enabled when CM55_0_SPID_DISABLE is \'0\' and CM55_0_SPID_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_0_spid_disable(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Secure non-invasive debug disable for CM55_0.\n\'1\': Disables non-invasive debug features when the processor is in Secure state.\n\'0\': Enables non-invasive debug features when the processor is in Secure state.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The non-invasive debug in secure state is only enabled when CM55_0_SPNID_DISABLE is \'0\' and CM55_0_SPNID_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_0_spnid_disable(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_DBG_DISABLE description."]
    #[inline(always)]
    pub fn cm55_1_dbg_disable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_NID_DISABLE description."]
    #[inline(always)]
    pub fn cm55_1_nid_disable(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_SPID_DISABLE description."]
    #[inline(always)]
    pub fn cm55_1_spid_disable(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Refer CM55_0_SPNID_DISABLE description."]
    #[inline(always)]
    pub fn cm55_1_spnid_disable(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the CM55_0 secure AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when CM0_DISABLE is \'0\' and CM0_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_0_secure_disable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the CM55_1 secure AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when CM55_DISABLE is \'0\' and CM55_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm55_1_secure_disable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for ApCtl {
    #[inline(always)]
    fn default() -> ApCtl {
        <crate::RegValueT<ApCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
