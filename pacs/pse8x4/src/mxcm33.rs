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
#[doc = r"MXCM33-0/1"]
unsafe impl ::core::marker::Send for super::Mxcm33 {}
unsafe impl ::core::marker::Sync for super::Mxcm33 {}
impl super::Mxcm33 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn cm33_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Command"]
    #[inline(always)]
    pub const fn cm33_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Cmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33Cmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn cm33_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm33Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "CM33 interrupt status"]
    #[inline(always)]
    pub const fn cm33_int_status(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm33IntStatus_SPEC, crate::common::R>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x40usize))
        }
    }

    #[doc = "CM33 NMI control"]
    #[inline(always)]
    pub const fn cm33_nmi_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm33NmiCtl_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x80usize))
        }
    }

    #[doc = "CM33 event control"]
    #[inline(always)]
    pub const fn cm33_event_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33EventCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33EventCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(192usize),
            )
        }
    }

    #[doc = "CM33 secure vector table base"]
    #[inline(always)]
    pub const fn cm33_s_vector_table_base(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33SVectorTableBase_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33SVectorTableBase_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }

    #[doc = "CM33 non-secure vector table base"]
    #[inline(always)]
    pub const fn cm33_ns_vector_table_base(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33NsVectorTableBase_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33NsVectorTableBase_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "CM33 protection context control"]
    #[inline(always)]
    pub const fn cm33_pc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33PcCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33PcCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "CM33 protection context 0 handler"]
    #[inline(always)]
    pub const fn cm33_pc0_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Pc0Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33Pc0Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8256usize),
            )
        }
    }

    #[doc = "CM33 protection context 1 handler"]
    #[inline(always)]
    pub const fn cm33_pc1_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Pc1Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33Pc1Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8448usize),
            )
        }
    }

    #[doc = "CM33 protection context 2 handler"]
    #[inline(always)]
    pub const fn cm33_pc2_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Pc2Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33Pc2Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8512usize),
            )
        }
    }

    #[doc = "CM33 protection context 3 handler"]
    #[inline(always)]
    pub const fn cm33_pc3_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm33Pc3Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm33Pc3Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8576usize),
            )
        }
    }

    #[doc = "CM33 system interrupt control"]
    #[inline(always)]
    pub const fn cm33_system_int_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm33SystemIntCtl_SPEC, crate::common::RW>,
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
pub struct Cm33Ctl_SPEC;
impl crate::sealed::RegSpec for Cm33Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Control"]
pub type Cm33Ctl = crate::RegValueT<Cm33Ctl_SPEC>;

impl Cm33Ctl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn cpu_wait(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locknsvtor(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locksvtaircr(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locksmpu(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locknsmpu(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locksau(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU floating point unit (FPU) exception mask for the CPU\'s FPCSR.IOC \'invalid operation\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt. \n\nNote: the ARM architecture does NOT support FPU exceptions; i.e. there is no precise FPU exception handler. Instead, FPU conditions are captured in the CPU\'s FPCSR register and the conditions are provided as CPU interface signals. The interface signals are \'masked\' with the fields provided by this register (CM33_CTL). The \'masked\' signals are reduced/OR-ed into a single CPU floating point interrupt signal. The associated CPU interrupt handler allows for imprecise handling of FPU exception conditions.\n\nNote: the CPU\'s FPCSR exception conditions are \'sticky\'. Typically, the CPU FPU interrupt handler will clear the exception condition(s) to \'0\'.\n\nNote: by default, the FPU exception masks are \'0\'. Therefore, FPU exception conditions will NOT activate the CPU\'s floating point interrupt."]
    #[inline(always)]
    pub fn ioc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn dzc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ofc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ufc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ixc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn idc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm33Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Cm33Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cm33Ctl {
    #[inline(always)]
    fn default() -> Cm33Ctl {
        <crate::RegValueT<Cm33Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33Cmd_SPEC;
impl crate::sealed::RegSpec for Cm33Cmd_SPEC {
    type DataType = u32;
}

#[doc = "Command"]
pub type Cm33Cmd = crate::RegValueT<Cm33Cmd_SPEC>;

impl Cm33Cmd {
    #[doc = "Processor enable:\n\'0\': Disabled. Processor clock is turned off and reset is activated. After SW clears this field to \'0\', HW automatically sets this field to \'1\'. This effectively results in a CM33 reset, followed by a CM33 warm boot.\n\'1\': Enabled.\nNote: The intent is that this bit is modified only through an external probe or by the other CM33 while this CM33 is in Sleep or DeepSleep power mode. If this field is cleared to \'0\' by this CM33 itself, it should be done under controlled conditions (such that undesirable side effects can be prevented).\n\nNote: The CM33 CPU has a AIRCR.SYSRESETREQ register field that allows the CM33 to reset the complete device (ENABLED only disables/enables the CM33), resulting in a warm boot. This CPU register field has similar \'built-in protection\' as this register to prevent accidental system writes (the upper 16-bits of the register need to be written with a 0x05fa key value; see CPU user manual for more details)."]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm33Cmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cm33Cmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cm33Cmd_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cm33Cmd_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33Cmd {
    #[inline(always)]
    fn default() -> Cm33Cmd {
        <crate::RegValueT<Cm33Cmd_SPEC> as RegisterValue<_>>::new(4194631682)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33Status_SPEC;
impl crate::sealed::RegSpec for Cm33Status_SPEC {
    type DataType = u32;
}

#[doc = "Status"]
pub type Cm33Status = crate::RegValueT<Cm33Status_SPEC>;

impl Cm33Status {
    #[doc = "Specifies if the CPU is in Active, Sleep or DeepSleep power mode:\n- Active power mode: SLEEPING is \'0\'.\n- Sleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'0\'.\n- DeepSleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'1\'."]
    #[inline(always)]
    pub fn sleeping(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm33Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,Cm33Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Specifies if the CPU is in Sleep or DeepSleep power mode. See SLEEPING field."]
    #[inline(always)]
    pub fn sleepdeep(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm33Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,Cm33Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33Status {
    #[inline(always)]
    fn default() -> Cm33Status {
        <crate::RegValueT<Cm33Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33IntStatus_SPEC;
impl crate::sealed::RegSpec for Cm33IntStatus_SPEC {
    type DataType = u32;
}

#[doc = "CM33 interrupt status"]
pub type Cm33IntStatus = crate::RegValueT<Cm33IntStatus_SPEC>;

impl Cm33IntStatus {
    #[doc = "Lowest CM33 activated system interrupt index for given CPU interrupt.\n\nMultiple system interrupts can be mapped on the same CPU interrupt. The selected system interrupt is the system interrupt with the lowest system interrupt index that has an activated interrupt request at the time of the fetch (system_interrupts\\[SYSTEM_INT_IDX\\] is \'1\'). \n\nThe CPU interrupt handler SW can read SYSTEM_INT_IDX to determine the system interrupt that activated the handler."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm33IntStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm33IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Valid indication for SYSTEM_INT_IDX. When \'0\', no system interrupt for CPU interrupt 0 is valid/activated."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm33IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm33IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33IntStatus {
    #[inline(always)]
    fn default() -> Cm33IntStatus {
        <crate::RegValueT<Cm33IntStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33NmiCtl_SPEC;
impl crate::sealed::RegSpec for Cm33NmiCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM33 NMI control"]
pub type Cm33NmiCtl = crate::RegValueT<Cm33NmiCtl_SPEC>;

impl Cm33NmiCtl {
    #[doc = "System interrupt select for CPU NMI. The reset value (\'1023\') ensures that the CPU NMI is NOT connected to any system interrupt after DeepSleep reset."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm33NmiCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm33NmiCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33NmiCtl {
    #[inline(always)]
    fn default() -> Cm33NmiCtl {
        <crate::RegValueT<Cm33NmiCtl_SPEC> as RegisterValue<_>>::new(1023)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33EventCtl_SPEC;
impl crate::sealed::RegSpec for Cm33EventCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM33 event control"]
pub type Cm33EventCtl = crate::RegValueT<Cm33EventCtl_SPEC>;

impl Cm33EventCtl {
    #[doc = "One mask bit for each CPU (other than itself).\n0: Mask is not set.\n1: RX event from the corresponding CPU is masked.\nBit 0: Other CM33 CPU event\nBit 1: CM55_0 CPU event\nBit 2: CM55_1 CPU event\nBit 3: CM55_2 CPU event\nBit 4: CM55_3 CPU event"]
    #[inline(always)]
    pub fn mask(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Cm33EventCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Cm33EventCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33EventCtl {
    #[inline(always)]
    fn default() -> Cm33EventCtl {
        <crate::RegValueT<Cm33EventCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33SVectorTableBase_SPEC;
impl crate::sealed::RegSpec for Cm33SVectorTableBase_SPEC {
    type DataType = u32;
}

#[doc = "CM33 secure vector table base"]
pub type Cm33SVectorTableBase = crate::RegValueT<Cm33SVectorTableBase_SPEC>;

impl Cm33SVectorTableBase {
    #[doc = "Address of CM33 secure vector table to be used at reset. \nDefault value:\nADDR25: 0x0200000 if PROM is present (points to Secure ROM start address i.e. 0x1000_0000).\nADDR25: 0x0680000 if PROM is not present (points to Secure RAMC0 start address i.e. 0x3400_0000)."]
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
        Cm33SVectorTableBase_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x1ffffff,
            1,
            0,
            u32,
            u32,
            Cm33SVectorTableBase_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm33SVectorTableBase {
    #[inline(always)]
    fn default() -> Cm33SVectorTableBase {
        <crate::RegValueT<Cm33SVectorTableBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33NsVectorTableBase_SPEC;
impl crate::sealed::RegSpec for Cm33NsVectorTableBase_SPEC {
    type DataType = u32;
}

#[doc = "CM33 non-secure vector table base"]
pub type Cm33NsVectorTableBase = crate::RegValueT<Cm33NsVectorTableBase_SPEC>;

impl Cm33NsVectorTableBase {
    #[doc = "Address of CM33 non-secure vector table to be used at reset.  Default value:\nADDR25: 0x0000000 if PROM is present (points to Non-Secure ROM start address i.e. 0x0000_0000).\nADDR25: 0x0480000 if PROM is not present (points to Non-Secure RAMC0 start address i.e. 0x2400_0000)."]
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
        Cm33NsVectorTableBase_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x1ffffff,
            1,
            0,
            u32,
            u32,
            Cm33NsVectorTableBase_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm33NsVectorTableBase {
    #[inline(always)]
    fn default() -> Cm33NsVectorTableBase {
        <crate::RegValueT<Cm33NsVectorTableBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33PcCtl_SPEC;
impl crate::sealed::RegSpec for Cm33PcCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM33 protection context control"]
pub type Cm33PcCtl = crate::RegValueT<Cm33PcCtl_SPEC>;

impl Cm33PcCtl {
    #[doc = "Valid fields for the protection context handler CM33_PCi_HANDLER registers:\nBit 0: Valid field for CM33_PC0_HANDLER.\nBit 1: Valid field for CM33_PC1_HANDLER.\nBit 2: Valid field for CM33_PC2_HANDLER.\nBit 3: Valid field for CM33_PC3_HANDLER."]
    #[inline(always)]
    pub fn valid(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cm33PcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cm33PcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33PcCtl {
    #[inline(always)]
    fn default() -> Cm33PcCtl {
        <crate::RegValueT<Cm33PcCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33Pc0Handler_SPEC;
impl crate::sealed::RegSpec for Cm33Pc0Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM33 protection context 0 handler"]
pub type Cm33Pc0Handler = crate::RegValueT<Cm33Pc0Handler_SPEC>;

impl Cm33Pc0Handler {
    #[doc = "Address of the protection context 0 handler. This field is used to detect entry to Cypress \'trusted\' code through an exception/interrupt."]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm33Pc0Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm33Pc0Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm33Pc0Handler {
    #[inline(always)]
    fn default() -> Cm33Pc0Handler {
        <crate::RegValueT<Cm33Pc0Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33Pc1Handler_SPEC;
impl crate::sealed::RegSpec for Cm33Pc1Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM33 protection context 1 handler"]
pub type Cm33Pc1Handler = crate::RegValueT<Cm33Pc1Handler_SPEC>;

impl Cm33Pc1Handler {
    #[doc = "Address of the protection context 1 handler."]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm33Pc1Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm33Pc1Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm33Pc1Handler {
    #[inline(always)]
    fn default() -> Cm33Pc1Handler {
        <crate::RegValueT<Cm33Pc1Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33Pc2Handler_SPEC;
impl crate::sealed::RegSpec for Cm33Pc2Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM33 protection context 2 handler"]
pub type Cm33Pc2Handler = crate::RegValueT<Cm33Pc2Handler_SPEC>;

impl Cm33Pc2Handler {
    #[doc = "Address of the protection context 2 handler."]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm33Pc2Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm33Pc2Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm33Pc2Handler {
    #[inline(always)]
    fn default() -> Cm33Pc2Handler {
        <crate::RegValueT<Cm33Pc2Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33Pc3Handler_SPEC;
impl crate::sealed::RegSpec for Cm33Pc3Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM33 protection context 3 handler"]
pub type Cm33Pc3Handler = crate::RegValueT<Cm33Pc3Handler_SPEC>;

impl Cm33Pc3Handler {
    #[doc = "Address of the protection context 3 handler."]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm33Pc3Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm33Pc3Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm33Pc3Handler {
    #[inline(always)]
    fn default() -> Cm33Pc3Handler {
        <crate::RegValueT<Cm33Pc3Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm33SystemIntCtl_SPEC;
impl crate::sealed::RegSpec for Cm33SystemIntCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM33 system interrupt control"]
pub type Cm33SystemIntCtl = crate::RegValueT<Cm33SystemIntCtl_SPEC>;

impl Cm33SystemIntCtl {
    #[doc = "CPU interrupt index (legal range \\[0, 15\\]). This field specifies to which CPU interrupt the system interrupt is mapped. E.g., if CPU_INT_IDX is \'6\', the system interrupt is mapped to CPU interrupt \'6\'.\n\nNote: it is possible to map multiple system interrupts to the same CPU interrupt. It is advised to assign different priorities to the CPU interrupts and to assign system interrupts to CPU interrupts accordingly.\n\nNote: CPU_INT_IDX register width is derived from mxcm33 parameter IRQ_IDX_WIDTH. \nIRQ_IDX_WIDTH  = (CM33_INT_NR == 16) ? 4 : 3"]
    #[inline(always)]
    pub fn cpu_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cm33SystemIntCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cm33SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interrupt enable:\n\'0\': Disabled. The system interrupt will NOT be mapped to any CPU interrupt.\n\'1\': Enabled. The system interrupt is mapped on CPU interrupt CPU_INT_IDX.\n\nNote: the CPUs have dedicated XXX_SYSTEM_INT_CTL registers. In other words, the CPUs can use different CPU interrupts for the same system interrupt. However, typically only one of the CPUs will have the ENABLED field of a specific system interrupt set to \'1\'."]
    #[inline(always)]
    pub fn cpu_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm33SystemIntCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,Cm33SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm33SystemIntCtl {
    #[inline(always)]
    fn default() -> Cm33SystemIntCtl {
        <crate::RegValueT<Cm33SystemIntCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
