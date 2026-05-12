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
#[doc = r"MXCM55-0/1"]
unsafe impl ::core::marker::Send for super::Mxcm55 {}
unsafe impl ::core::marker::Sync for super::Mxcm55 {}
impl super::Mxcm55 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn cm55_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm55Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Command"]
    #[inline(always)]
    pub const fn cm55_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55Cmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm55Cmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn cm55_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm55Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "TCM control"]
    #[inline(always)]
    pub const fn cm55_tcm_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55TcmCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm55TcmCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "CM55 interrupt status"]
    #[inline(always)]
    pub const fn cm55_int_status(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm55IntStatus_SPEC, crate::common::R>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x40usize))
        }
    }

    #[doc = "CM55 NMI control"]
    #[inline(always)]
    pub const fn cm55_nmi_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm55NmiCtl_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x80usize))
        }
    }

    #[doc = "CM55 EVENT control"]
    #[inline(always)]
    pub const fn cm55_event_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55EventCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm55EventCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(192usize),
            )
        }
    }

    #[doc = "CM55 secure vector table base"]
    #[inline(always)]
    pub const fn cm55_s_vector_table_base(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55SVectorTableBase_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm55SVectorTableBase_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }

    #[doc = "CM55 non-secure vector table base"]
    #[inline(always)]
    pub const fn cm55_ns_vector_table_base(
        &self,
    ) -> &'static crate::common::Reg<self::Cm55NsVectorTableBase_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm55NsVectorTableBase_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "Wounding"]
    #[inline(always)]
    pub const fn wounding(
        &self,
    ) -> &'static crate::common::Reg<self::Wounding_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Wounding_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8384usize),
            )
        }
    }

    #[doc = "CM55 system interrupt control"]
    #[inline(always)]
    pub const fn cm55_system_int_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm55SystemIntCtl_SPEC, crate::common::RW>,
        1023,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8000usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55Ctl_SPEC;
impl crate::sealed::RegSpec for Cm55Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Control"]
pub type Cm55Ctl = crate::RegValueT<Cm55Ctl_SPEC>;

impl Cm55Ctl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn cpu_wait(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locknsvtor(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locksvtaircr(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locksmpu(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locknsmpu(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locksau(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lockpahb(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lockdcaic(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Asserting this bit prevents changes to the TCM configuration. All writes to the registers are ignored.\n\'1\': Disables writes to the ITCMCR, DTCMCR from software or from a debug agent connected to the processor.\n\'0\': Unlocks these registers."]
    #[inline(always)]
    pub fn locktcm(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Asserting this bit prevents changes to the security gating configuration of the ITCM.\n\'1\': Disables writes to the ITGUCTRL, ITGU_LUTn from software or from a debug agent connected to the processor.\n\'0\': Unlocks these registers."]
    #[inline(always)]
    pub fn lockitgu(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Asserting this bit prevents changes to the security gating configuration of the DTCM.\n\'1\': Disables writes to the DTGUCTRL, DTGU_LUTn from software or from a debug agent connected to the processor.\n\'0\': Unlocks these registers."]
    #[inline(always)]
    pub fn lockdtgu(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU floating point unit (FPU) exception mask for the CPU\'s FPCSR.IOC \'invalid operation\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt. \n\nNote: the ARM architecture does NOT support FPU exceptions; i.e. there is no precise FPU exception handler. Instead, FPU conditions are captured in the CPU\'s FPCSR register and the conditions are provided as CPU interface signals. The interface signals are \'masked\' with the fields provided by this register (CM55_CTL). The \'masked\' signals are reduced/OR-ed into a single CPU floating point interrupt signal. The associated CPU interrupt handler allows for imprecise handling of FPU exception conditions.\n\nNote: the CPU\'s FPCSR exception conditions are \'sticky\'. Typically, the CPU FPU interrupt handler will clear the exception condition(s) to \'0\'.\n\nNote: by default, the FPU exception masks are \'0\'. Therefore, FPU exception conditions will NOT activate the CPU\'s floating point interrupt."]
    #[inline(always)]
    pub fn ioc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn dzc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ofc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ufc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ixc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn idc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm55Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Cm55Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cm55Ctl {
    #[inline(always)]
    fn default() -> Cm55Ctl {
        <crate::RegValueT<Cm55Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55Cmd_SPEC;
impl crate::sealed::RegSpec for Cm55Cmd_SPEC {
    type DataType = u32;
}

#[doc = "Command"]
pub type Cm55Cmd = crate::RegValueT<Cm55Cmd_SPEC>;

impl Cm55Cmd {
    #[doc = "CM55 Processor reset:\n\'1\': RESET. Processor reset is activated. After SW set this field to \'1\', HW automatically clears this field to \'0\'. This effectively results in a CM55 reset, followed by a CM55 warm boot. This bit effectively enables WARM_RST state of the CM55 PPU and works only when dynamic transitions are enabled in CM55 PPU.\n\'0\': No reset of CM55.\nNote: The intent is that this bit is modified only through an external probe or by the other CPU while this CM55 is in Sleep or DeepSleep. If this field is set to \'1\' by this CM55 itself, it should be done under controlled conditions (such that undesirable side effects can be prevented).\n\nNote: The CM55 CPU has a AIRCR.SYSRESETREQ register field that allows the CM55 to reset the complete device (RESET field in this register only resets the CM55), resulting in a warm boot. This CPU register field has similar \'built-in protection\' as this register to prevent accidental system writes (the upper 16-bits of the register need to be written with a 0x05fa key value; see CPU user manual for more details)."]
    #[inline(always)]
    pub fn reset(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm55Cmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cm55Cmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cm55Cmd_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cm55Cmd_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55Cmd {
    #[inline(always)]
    fn default() -> Cm55Cmd {
        <crate::RegValueT<Cm55Cmd_SPEC> as RegisterValue<_>>::new(4194631680)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55Status_SPEC;
impl crate::sealed::RegSpec for Cm55Status_SPEC {
    type DataType = u32;
}

#[doc = "Status"]
pub type Cm55Status = crate::RegValueT<Cm55Status_SPEC>;

impl Cm55Status {
    #[doc = "Specifies if the CPU is in Active, Sleep or DeepSleep power mode:\n- Active power mode: SLEEPING is \'0\'.\n- Sleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'0\'.\n- DeepSleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'1\'."]
    #[inline(always)]
    pub fn sleeping(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm55Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,Cm55Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Specifies if the CPU is in Sleep or DeepSleep power mode. See SLEEPING field."]
    #[inline(always)]
    pub fn sleepdeep(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm55Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,Cm55Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55Status {
    #[inline(always)]
    fn default() -> Cm55Status {
        <crate::RegValueT<Cm55Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55TcmCtl_SPEC;
impl crate::sealed::RegSpec for Cm55TcmCtl_SPEC {
    type DataType = u32;
}

#[doc = "TCM control"]
pub type Cm55TcmCtl = crate::RegValueT<Cm55TcmCtl_SPEC>;

impl Cm55TcmCtl {
    #[doc = "ITCM read wait states (writes have no wait states).\n\'0\': 0 wait states.\n\'1\': 1 wait state."]
    #[inline(always)]
    pub fn itcm_read_ws(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm55TcmCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Cm55TcmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DTCM read wait states (writes have no wait states).\n\'0\': 0 wait states.\n\'1\': 1 wait state."]
    #[inline(always)]
    pub fn dtcm_read_ws(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Cm55TcmCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,Cm55TcmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55TcmCtl {
    #[inline(always)]
    fn default() -> Cm55TcmCtl {
        <crate::RegValueT<Cm55TcmCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55IntStatus_SPEC;
impl crate::sealed::RegSpec for Cm55IntStatus_SPEC {
    type DataType = u32;
}

#[doc = "CM55 interrupt status"]
pub type Cm55IntStatus = crate::RegValueT<Cm55IntStatus_SPEC>;

impl Cm55IntStatus {
    #[doc = "Lowest CM55 activated system interrupt index for given CPU interrupt.\n\nMultiple system interrupts can be mapped on the same CPU interrupt. The selected system interrupt is the system interrupt with the lowest system interrupt index that has an activated interrupt request at the time of the fetch (system_interrupts\\[SYSTEM_INT_IDX\\] is \'1\'). \n\nThe CPU interrupt handler SW can read SYSTEM_INT_IDX to determine the system interrupt that activated the handler."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm55IntStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm55IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Valid indication for SYSTEM_INT_IDX. When \'0\', no system interrupt for CPU interrupt 0 is valid/activated."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm55IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm55IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55IntStatus {
    #[inline(always)]
    fn default() -> Cm55IntStatus {
        <crate::RegValueT<Cm55IntStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55NmiCtl_SPEC;
impl crate::sealed::RegSpec for Cm55NmiCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM55 NMI control"]
pub type Cm55NmiCtl = crate::RegValueT<Cm55NmiCtl_SPEC>;

impl Cm55NmiCtl {
    #[doc = "System interrupt select for CPU NMI. The reset value (\'1023\') ensures that the CPU NMI is NOT connected to any system interrupt after DeepSleep reset."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm55NmiCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm55NmiCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55NmiCtl {
    #[inline(always)]
    fn default() -> Cm55NmiCtl {
        <crate::RegValueT<Cm55NmiCtl_SPEC> as RegisterValue<_>>::new(1023)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55EventCtl_SPEC;
impl crate::sealed::RegSpec for Cm55EventCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM55 EVENT control"]
pub type Cm55EventCtl = crate::RegValueT<Cm55EventCtl_SPEC>;

impl Cm55EventCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn mask(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Cm55EventCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Cm55EventCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55EventCtl {
    #[inline(always)]
    fn default() -> Cm55EventCtl {
        <crate::RegValueT<Cm55EventCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55SVectorTableBase_SPEC;
impl crate::sealed::RegSpec for Cm55SVectorTableBase_SPEC {
    type DataType = u32;
}

#[doc = "CM55 secure vector table base"]
pub type Cm55SVectorTableBase = crate::RegValueT<Cm55SVectorTableBase_SPEC>;

impl Cm55SVectorTableBase {
    #[doc = "Address of CM55 secure vector table to be used at reset. \nDefault value:\nADDR25: 0x0200000 (points to Secure TCM start address i.e. 0x1000_0000)."]
    #[inline(always)]
    pub fn addr25(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x1ffffff,
        1,
        0,
        u32,
        u32,
        Cm55SVectorTableBase_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x1ffffff,
            1,
            0,
            u32,
            u32,
            Cm55SVectorTableBase_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm55SVectorTableBase {
    #[inline(always)]
    fn default() -> Cm55SVectorTableBase {
        <crate::RegValueT<Cm55SVectorTableBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55NsVectorTableBase_SPEC;
impl crate::sealed::RegSpec for Cm55NsVectorTableBase_SPEC {
    type DataType = u32;
}

#[doc = "CM55 non-secure vector table base"]
pub type Cm55NsVectorTableBase = crate::RegValueT<Cm55NsVectorTableBase_SPEC>;

impl Cm55NsVectorTableBase {
    #[doc = "Address of CM55 non-secure vector table to be used at reset. \nDefault value:\nADDR25: 0x0000000 (points to Non-Secure TCM start address i.e. 0x0000_0000)."]
    #[inline(always)]
    pub fn addr25(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x1ffffff,
        1,
        0,
        u32,
        u32,
        Cm55NsVectorTableBase_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x1ffffff,
            1,
            0,
            u32,
            u32,
            Cm55NsVectorTableBase_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm55NsVectorTableBase {
    #[inline(always)]
    fn default() -> Cm55NsVectorTableBase {
        <crate::RegValueT<Cm55NsVectorTableBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wounding_SPEC;
impl crate::sealed::RegSpec for Wounding_SPEC {
    type DataType = u32;
}

#[doc = "Wounding"]
pub type Wounding = crate::RegValueT<Wounding_SPEC>;

impl Wounding {
    #[doc = "When set to \'1\', disables support for CM55 FPU."]
    #[inline(always)]
    pub fn fpu_wound(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Wounding_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Wounding_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Wounding {
    #[inline(always)]
    fn default() -> Wounding {
        <crate::RegValueT<Wounding_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm55SystemIntCtl_SPEC;
impl crate::sealed::RegSpec for Cm55SystemIntCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM55 system interrupt control"]
pub type Cm55SystemIntCtl = crate::RegValueT<Cm55SystemIntCtl_SPEC>;

impl Cm55SystemIntCtl {
    #[doc = "CPU interrupt index (legal range \\[0, 7\\]). This field specifies to which CPU interrupt the system interrupt is mapped. E.g., if CPU_INT_IDX is \'6\', the system interrupt is mapped to CPU interrupt \'6\'.\n\nNote: it is possible to map multiple system interrupts to the same CPU interrupt. It is advised to assign different priorities to the CPU interrupts and to assign system interrupts to CPU interrupts accordingly."]
    #[inline(always)]
    pub fn cpu_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cm55SystemIntCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cm55SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interrupt enable:\n\'0\': Disabled. The system interrupt will NOT be mapped to any CPU interrupt.\n\'1\': Enabled. The system interrupt is mapped on CPU interrupt CPU_INT_IDX.\n\nNote: the CPUs have dedicated XXX_SYSTEM_INT_CTL registers. In other words, the CPUs can use different CPU interrupts for the same system interrupt. However, typically only one of the CPUs will have the ENABLED field of a specific system interrupt set to \'1\'."]
    #[inline(always)]
    pub fn cpu_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm55SystemIntCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,Cm55SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm55SystemIntCtl {
    #[inline(always)]
    fn default() -> Cm55SystemIntCtl {
        <crate::RegValueT<Cm55SystemIntCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
