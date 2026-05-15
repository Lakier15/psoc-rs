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
#[doc = r"Top level section for IP generation only, contains IP memory map"]
unsafe impl ::core::marker::Send for super::U55 {}
unsafe impl ::core::marker::Sync for super::U55 {}
impl super::U55 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "Page BASE"]
    #[inline(always)]
    pub const fn base_1_0(self) -> crate::u55::Base10 {
        unsafe { crate::u55::_Base10::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "Page BASE_POINTERS"]
    #[inline(always)]
    pub const fn base_pointers_1_0(self) -> crate::u55::BasePointers10 {
        unsafe {
            crate::u55::_BasePointers10::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(128usize))
        }
    }

    #[doc = "Page PMU"]
    #[inline(always)]
    pub const fn page_pmu_1_0(self) -> crate::u55::PagePmu10 {
        unsafe { crate::u55::_PagePmu10::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(256usize)) }
    }

    #[doc = "Page ID and Component ID"]
    #[inline(always)]
    pub const fn page_id_1_0(self) -> crate::u55::PageId10 {
        unsafe { crate::u55::_PageId10::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3840usize)) }
    }

    #[doc = "System configuration settings"]
    #[inline(always)]
    pub const fn mxu55_ctl_1_0(self) -> crate::u55::Mxu55Ctl10 {
        unsafe { crate::u55::_Mxu55Ctl10::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(4096usize)) }
    }

    #[doc = "Power Policy Unit Registers for System RAM"]
    #[inline(always)]
    pub const fn mxu55_ppu(self) -> crate::u55::Mxu55Ppu {
        unsafe { crate::u55::_Mxu55Ppu::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(8192usize)) }
    }

    #[doc = "Power Domain Controller"]
    #[inline(always)]
    pub const fn pd(self) -> crate::u55::Pd {
        unsafe { crate::u55::_Pd::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(12288usize)) }
    }
}

#[doc = "Page BASE"]
#[non_exhaustive]
pub struct _Base10;

#[doc = "Page BASE"]
pub type Base10 = &'static _Base10;

unsafe impl ::core::marker::Sync for _Base10 {}
impl _Base10 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "ID Register"]
    #[inline(always)]
    pub const fn id(&self) -> &'static crate::common::Reg<base_1_0::Id_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<base_1_0::Id_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Register describes the current operating status of the NPU"]
    #[inline(always)]
    pub const fn status(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<base_1_0::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Command register, reads as last written command"]
    #[inline(always)]
    pub const fn cmd(&self) -> &'static crate::common::Reg<base_1_0::Cmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Cmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Request Reset and new security mode"]
    #[inline(always)]
    pub const fn reset(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Reset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Reset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Base address of Command-queue bits \\[31 downto 0\\]. The address is 4-byte-aligned"]
    #[inline(always)]
    pub const fn qbase0(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Qbase0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Qbase0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Address extension bits \\[47 downto 32\\] for queue base"]
    #[inline(always)]
    pub const fn qbase1(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Qbase1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Qbase1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Read offset in the command stream in bytes. Multiples of 4 in the range 0-16 MB"]
    #[inline(always)]
    pub const fn qread(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Qread_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<base_1_0::Qread_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "AXI configuration for the command stream in the range 0-3. Same encoding as for REGIONCFG"]
    #[inline(always)]
    pub const fn qconfig(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Qconfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Qconfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Size of the command stream in bytes. Multiples of 4 in the range 0-16 MB"]
    #[inline(always)]
    pub const fn qsize(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Qsize_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Qsize_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Protection level configured for the NPU when acting as an AXI master"]
    #[inline(always)]
    pub const fn prot(&self) -> &'static crate::common::Reg<base_1_0::Prot_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<base_1_0::Prot_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "RTL configuration"]
    #[inline(always)]
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Config_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<base_1_0::Config_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Lock register. This register is designed for driver use and does not affect NPU functionality"]
    #[inline(always)]
    pub const fn lock(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Lock_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Lock_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }

    #[doc = "Base pointer configuration. Bits\\[2*k+1 downto 2*k\\] give the memory type for REGION\\[k\\]"]
    #[inline(always)]
    pub const fn regioncfg(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::Regioncfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::Regioncfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "AXI limits for port 0 counter 0"]
    #[inline(always)]
    pub const fn axi_limit0(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::AxiLimit0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::AxiLimit0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "AXI limits for port 0 counter 1"]
    #[inline(always)]
    pub const fn axi_limit1(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::AxiLimit1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::AxiLimit1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "AXI limits for port 1 counter 2"]
    #[inline(always)]
    pub const fn axi_limit2(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::AxiLimit2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::AxiLimit2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "AXI limits for port 1 counter 3"]
    #[inline(always)]
    pub const fn axi_limit3(
        &self,
    ) -> &'static crate::common::Reg<base_1_0::AxiLimit3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_1_0::AxiLimit3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }
}

unsafe impl AsPtr for _Base10 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod base_1_0 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Id_SPEC;
    impl crate::sealed::RegSpec for Id_SPEC {
        type DataType = u32;
    }

    #[doc = "ID Register"]
    pub type Id = crate::RegValueT<Id_SPEC>;

    impl Id {
        #[doc = "This is the version of the product \n(Implementation-defined)"]
        #[inline(always)]
        pub fn version_status(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Id_SPEC, crate::common::R> {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This is the n for the P-part of an RnPn release number"]
        #[inline(always)]
        pub fn version_minor(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Id_SPEC, crate::common::R> {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This is the n for the R-part of an RnPn release number"]
        #[inline(always)]
        pub fn version_major(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Id_SPEC, crate::common::R> {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This is the X-part of the ML00X product number\n(Implementation-defined)"]
        #[inline(always)]
        pub fn product_major(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Id_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This is the patch number of the architecture version a.b\n(Implementation-defined)"]
        #[inline(always)]
        pub fn arch_patch_rev(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Id_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This is the minor architecture version number, b in the architecture version a.b\n(Implementation-defined)"]
        #[inline(always)]
        pub fn arch_minor_rev(
            self,
        ) -> crate::common::RegisterField<20, 0xff, 1, 0, u8, u8, Id_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<20,0xff,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This is the major architecture version number, a in the architecture version a.b\n(Implementation-defined)"]
        #[inline(always)]
        pub fn arch_major_rev(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Id_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Id {
        #[inline(always)]
        fn default() -> Id {
            <crate::RegValueT<Id_SPEC> as RegisterValue<_>>::new(269500929)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "Register describes the current operating status of the NPU"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "NPU state; 0 = Stopped, 1 = Running"]
        #[inline(always)]
        pub fn state(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Raw IRQ status: 0 = IRQ not raised, 1 = IRQ raised. IRQ is\ncleared using command register bit 1."]
        #[inline(always)]
        pub fn irq_raised(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0=OK, 1=Bus abort detected and processing halted (the\nNPU has reached IDLE state and does not start to process\nany more commands/AXI transactions). Can only be cleared\nby a reset."]
        #[inline(always)]
        pub fn bus_status(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Reset is ongoing and only this register can be read (other\nregisters read as 0 and writes are ignored). A value of 0\nmeans the NPU is not being reset and can be accessed as\nnormal."]
        #[inline(always)]
        pub fn reset_status(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0=No error, 1=Command-stream parsing error detected. Can\nonly be cleared by a reset."]
        #[inline(always)]
        pub fn cmd_parse_error(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0=Not reached, 1=Reached. Cleared by writing QBASE or\nQSIZE when the NPU is in stopped state."]
        #[inline(always)]
        pub fn cmd_end_reached(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0=No PMU IRQ, 1=PMU IRQ raised. Cleared by using\ncommand register bit 1"]
        #[inline(always)]
        pub fn pmu_irq_raised(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Faulting interface on bus abort. 0=AXI-M0, 1=AXI-M1"]
        #[inline(always)]
        pub fn faulting_interface(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<11,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Faulting channel on a bus abort. Read: 0=Cmd, 1=IFM,\n2=Weights, 3=Scale+Bias, 4=Mem2Mem; Write: 8=OFM,\n9=Mem2Mem"]
        #[inline(always)]
        pub fn faulting_channel(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "IRQ History mask\nThis is used for debug purposes. Each IRQ or Event operation provides a 16-bit mask which is logically ORed into these bits. The bits can be cleared using the command register."]
        #[inline(always)]
        pub fn irq_history_mask(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Status_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(8)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd_SPEC;
    impl crate::sealed::RegSpec for Cmd_SPEC {
        type DataType = u32;
    }

    #[doc = "Command register, reads as last written command"]
    pub type Cmd = crate::RegValueT<Cmd_SPEC>;

    impl Cmd {
        #[doc = "Write 1 to transition the NPU to running state. Writing 0 has no effect."]
        #[inline(always)]
        pub fn transition_to_running_state(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Cmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Write 1 to clear the IRQ status in the STATUS register. Writing 0 has no effect."]
        #[inline(always)]
        pub fn clear_irq(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Cmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Write 1 to this bit to enable clock off using the Clock Q-interface and enable the main clock gate."]
        #[inline(always)]
        pub fn clock_q_enable(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Cmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Write 1 to this bit to enable power off using the Power Q-interface."]
        #[inline(always)]
        pub fn power_q_enable(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Cmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Clears the IRQ history mask.\nWhen bit k is set, then the corresponding bit k of the STATUS register (IRQ history) is cleared."]
        #[inline(always)]
        pub fn clear_irq_history(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cmd_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cmd_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cmd {
        #[inline(always)]
        fn default() -> Cmd {
            <crate::RegValueT<Cmd_SPEC> as RegisterValue<_>>::new(12)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Reset_SPEC;
    impl crate::sealed::RegSpec for Reset_SPEC {
        type DataType = u32;
    }

    #[doc = "Request Reset and new security mode"]
    pub type Reset = crate::RegValueT<Reset_SPEC>;

    impl Reset {
        #[doc = "Current privilege level: 0=User (default), 1=Privileged"]
        #[inline(always)]
        pub fn pending_cpl(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Reset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Reset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Current security level: 0=Secure (default), 1=Non secure"]
        #[inline(always)]
        pub fn pending_csl(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Reset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Reset_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Reset {
        #[inline(always)]
        fn default() -> Reset {
            <crate::RegValueT<Reset_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Qbase0_SPEC;
    impl crate::sealed::RegSpec for Qbase0_SPEC {
        type DataType = u32;
    }

    #[doc = "Base address of Command-queue bits \\[31 downto 0\\]. The address is 4-byte-aligned"]
    pub type Qbase0 = crate::RegValueT<Qbase0_SPEC>;

    impl Qbase0 {
        #[doc = "The 4-byte-aligned lower bytes of the base address value for the command stream."]
        #[inline(always)]
        pub fn qbase0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Qbase0_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Qbase0_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Qbase0 {
        #[inline(always)]
        fn default() -> Qbase0 {
            <crate::RegValueT<Qbase0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Qbase1_SPEC;
    impl crate::sealed::RegSpec for Qbase1_SPEC {
        type DataType = u32;
    }

    #[doc = "Address extension bits \\[47 downto 32\\] for queue base"]
    pub type Qbase1 = crate::RegValueT<Qbase1_SPEC>;

    impl Qbase1 {
        #[doc = "The 4-byte-aligned upper bytes of the base address value for the command stream"]
        #[inline(always)]
        pub fn qbase1(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Qbase1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Qbase1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Qbase1 {
        #[inline(always)]
        fn default() -> Qbase1 {
            <crate::RegValueT<Qbase1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Qread_SPEC;
    impl crate::sealed::RegSpec for Qread_SPEC {
        type DataType = u32;
    }

    #[doc = "Read offset in the command stream in bytes. Multiples of 4 in the range 0-16 MB"]
    pub type Qread = crate::RegValueT<Qread_SPEC>;

    impl Qread {
        #[doc = "The read offset of the current command under execution"]
        #[inline(always)]
        pub fn qread(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Qread_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Qread_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Qread {
        #[inline(always)]
        fn default() -> Qread {
            <crate::RegValueT<Qread_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Qconfig_SPEC;
    impl crate::sealed::RegSpec for Qconfig_SPEC {
        type DataType = u32;
    }

    #[doc = "AXI configuration for the command stream in the range 0-3. Same encoding as for REGIONCFG"]
    pub type Qconfig = crate::RegValueT<Qconfig_SPEC>;

    impl Qconfig {
        #[doc = "AXI configuration for the command stream in the range 0-3"]
        #[inline(always)]
        pub fn qconfig(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Qconfig_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Qconfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Qconfig {
        #[inline(always)]
        fn default() -> Qconfig {
            <crate::RegValueT<Qconfig_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Qsize_SPEC;
    impl crate::sealed::RegSpec for Qsize_SPEC {
        type DataType = u32;
    }

    #[doc = "Size of the command stream in bytes. Multiples of 4 in the range 0-16 MB"]
    pub type Qsize = crate::RegValueT<Qsize_SPEC>;

    impl Qsize {
        #[doc = "Size of the next command stream to be executed by the NPU"]
        #[inline(always)]
        pub fn qsize(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Qsize_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Qsize_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Qsize {
        #[inline(always)]
        fn default() -> Qsize {
            <crate::RegValueT<Qsize_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prot_SPEC;
    impl crate::sealed::RegSpec for Prot_SPEC {
        type DataType = u32;
    }

    #[doc = "Protection level configured for the NPU when acting as an AXI master"]
    pub type Prot = crate::RegValueT<Prot_SPEC>;

    impl Prot {
        #[doc = "Current privilege level.\n0 = User\n1 = Privilege\n\nThis is used as AxPROT\\[0\\] when the NPU is a master.\n- After hard reset, this is set to Power-on-reset privilege level (PORPL).\n- After soft reset, this is set to pending_CPL, if PPROT\\[0\\]==1, otherwise it is set to 0. For this to be effective, there must be a system-level MPU built for the system.\n\nDepends on ROT_INIT.PRIVILEGE_LEVEL"]
        #[inline(always)]
        pub fn active_cpl(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Prot_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0, 1, 0, Prot_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Current security level.\n0 = Secure\n1 = Non-secure\n\nThis is used as AxPROT\\[1\\] when the NPU is a master and set from Pending CSL after the reset is complete.\n- After a hard reset, this is set to Power-on-reset security level (PORSL), which allows for CPUs that do not support TrustZone.\n- After a soft reset, this is set to pending_CSL, if PPROT\\[1\\]==0, otherwise it is set to 1. For this to be effective, there must be a memory-protection controller included in the system.\n\nDepends on ROT_INIT.SECURITY_LEVEL"]
        #[inline(always)]
        pub fn active_csl(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Prot_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1, 1, 0, Prot_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Prot {
        #[inline(always)]
        fn default() -> Prot {
            <crate::RegValueT<Prot_SPEC> as RegisterValue<_>>::new(2)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "RTL configuration"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "The log2(macs/clock cycle). Valid encoding range is 5-8 for 32-256 MACs/clock cycle.\n5 = 2^5 MACS/cycle\n6 = 2^6 MACS/cycle\n7 = 2^7 MACS/cycle\n8 = 2^8 MACS/cycle"]
        #[inline(always)]
        pub fn macs_per_cc(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Config_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Config_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command stream version accepted by this NPU"]
        #[inline(always)]
        pub fn cmd_stream_version(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Config_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Config_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Size in KB of SHRAM in the range 8-48.\n0x10 = 16KB\n0x18 = 24KB\n0x30 = 48KB"]
        #[inline(always)]
        pub fn shram_size(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Config_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Config_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Product configuration\n(implementation defined)"]
        #[inline(always)]
        pub fn product(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Config_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,Config_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config {
        #[inline(always)]
        fn default() -> Config {
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(6151)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lock_SPEC;
    impl crate::sealed::RegSpec for Lock_SPEC {
        type DataType = u32;
    }

    #[doc = "Lock register. This register is designed for driver use and does not affect NPU functionality"]
    pub type Lock = crate::RegValueT<Lock_SPEC>;

    impl Lock {
        #[doc = "This register is designed for driver use and does not affect NPU functionality."]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Lock_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Lock_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Lock {
        #[inline(always)]
        fn default() -> Lock {
            <crate::RegValueT<Lock_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Regioncfg_SPEC;
    impl crate::sealed::RegSpec for Regioncfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Base pointer configuration. Bits\\[2*k+1 downto 2*k\\] give the memory type for REGION\\[k\\]"]
    pub type Regioncfg = crate::RegValueT<Regioncfg_SPEC>;

    impl Regioncfg {
        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region0(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region1(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region2(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region3(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region4(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region5(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "same description as REGION7 field."]
        #[inline(always)]
        pub fn region6(
            self,
        ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0 = AXI0 port, outstanding counter 0; AXI limits are set by the AXI_LIMIT0 register.\n1 = AXI0 port, outstanding counter 1; AXI limits are set by the AXI_LIMIT1 register.\n2 = AXI1 port, outstanding counter 2; AXI limits are set by the AXI_LIMIT2 register.\n3 = AXI1 port, outstanding counter 3; AXI limits are set by the AXI_LIMIT3 register."]
        #[inline(always)]
        pub fn region7(
            self,
        ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, Regioncfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3,1,0,u8,u8,Regioncfg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Regioncfg {
        #[inline(always)]
        fn default() -> Regioncfg {
            <crate::RegValueT<Regioncfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AxiLimit0_SPEC;
    impl crate::sealed::RegSpec for AxiLimit0_SPEC {
        type DataType = u32;
    }

    #[doc = "AXI limits for port 0 counter 0"]
    pub type AxiLimit0 = crate::RegValueT<AxiLimit0_SPEC>;

    impl AxiLimit0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn max_beats(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, AxiLimit0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,AxiLimit0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Memtype."]
        #[inline(always)]
        pub fn memtype(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, AxiLimit0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,AxiLimit0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI read transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_read_m1(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, AxiLimit0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,AxiLimit0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI write transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_write_m1(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, AxiLimit0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,AxiLimit0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AxiLimit0 {
        #[inline(always)]
        fn default() -> AxiLimit0 {
            <crate::RegValueT<AxiLimit0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AxiLimit1_SPEC;
    impl crate::sealed::RegSpec for AxiLimit1_SPEC {
        type DataType = u32;
    }

    #[doc = "AXI limits for port 0 counter 1"]
    pub type AxiLimit1 = crate::RegValueT<AxiLimit1_SPEC>;

    impl AxiLimit1 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn max_beats(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, AxiLimit1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,AxiLimit1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Memtype."]
        #[inline(always)]
        pub fn memtype(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, AxiLimit1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,AxiLimit1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI read transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_read_m1(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, AxiLimit1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,AxiLimit1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI write transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_write_m1(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, AxiLimit1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,AxiLimit1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AxiLimit1 {
        #[inline(always)]
        fn default() -> AxiLimit1 {
            <crate::RegValueT<AxiLimit1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AxiLimit2_SPEC;
    impl crate::sealed::RegSpec for AxiLimit2_SPEC {
        type DataType = u32;
    }

    #[doc = "AXI limits for port 1 counter 2"]
    pub type AxiLimit2 = crate::RegValueT<AxiLimit2_SPEC>;

    impl AxiLimit2 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn max_beats(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, AxiLimit2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,AxiLimit2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Memtype."]
        #[inline(always)]
        pub fn memtype(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, AxiLimit2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,AxiLimit2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI read transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_read_m1(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, AxiLimit2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,AxiLimit2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI write transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_write_m1(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, AxiLimit2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,AxiLimit2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AxiLimit2 {
        #[inline(always)]
        fn default() -> AxiLimit2 {
            <crate::RegValueT<AxiLimit2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AxiLimit3_SPEC;
    impl crate::sealed::RegSpec for AxiLimit3_SPEC {
        type DataType = u32;
    }

    #[doc = "AXI limits for port 1 counter 3"]
    pub type AxiLimit3 = crate::RegValueT<AxiLimit3_SPEC>;

    impl AxiLimit3 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn max_beats(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, AxiLimit3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,AxiLimit3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Memtype."]
        #[inline(always)]
        pub fn memtype(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, AxiLimit3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,AxiLimit3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI read transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_read_m1(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, AxiLimit3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,AxiLimit3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Maximum number of outstanding AXI write transactions, in range 0-15"]
        #[inline(always)]
        pub fn max_outstanding_write_m1(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, AxiLimit3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,AxiLimit3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AxiLimit3 {
        #[inline(always)]
        fn default() -> AxiLimit3 {
            <crate::RegValueT<AxiLimit3_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Page BASE_POINTERS"]
#[non_exhaustive]
pub struct _BasePointers10;

#[doc = "Page BASE_POINTERS"]
pub type BasePointers10 = &'static _BasePointers10;

unsafe impl ::core::marker::Sync for _BasePointers10 {}
impl _BasePointers10 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Lower 32 bits of the base pointer for region index 0"]
    #[inline(always)]
    pub const fn basep0(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 0"]
    #[inline(always)]
    pub const fn basep1(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 1"]
    #[inline(always)]
    pub const fn basep2(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 1"]
    #[inline(always)]
    pub const fn basep3(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 2"]
    #[inline(always)]
    pub const fn basep4(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 2"]
    #[inline(always)]
    pub const fn basep5(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 3"]
    #[inline(always)]
    pub const fn basep6(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 3"]
    #[inline(always)]
    pub const fn basep7(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 4"]
    #[inline(always)]
    pub const fn basep8(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep8_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep8_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 4"]
    #[inline(always)]
    pub const fn basep9(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep9_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep9_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 5"]
    #[inline(always)]
    pub const fn basep10(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep10_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep10_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 5"]
    #[inline(always)]
    pub const fn basep11(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep11_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep11_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 6"]
    #[inline(always)]
    pub const fn basep12(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep12_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep12_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 6"]
    #[inline(always)]
    pub const fn basep13(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep13_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep13_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Lower 32 bits of the base pointer for region index 7"]
    #[inline(always)]
    pub const fn basep14(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep14_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep14_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Upper 32-bits of the base pointer for region index 7"]
    #[inline(always)]
    pub const fn basep15(
        &self,
    ) -> &'static crate::common::Reg<base_pointers_1_0::Basep15_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<base_pointers_1_0::Basep15_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }
}

unsafe impl AsPtr for _BasePointers10 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod base_pointers_1_0 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep0_SPEC;
    impl crate::sealed::RegSpec for Basep0_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 0"]
    pub type Basep0 = crate::RegValueT<Basep0_SPEC>;

    impl Basep0 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep0_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep0_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep0 {
        #[inline(always)]
        fn default() -> Basep0 {
            <crate::RegValueT<Basep0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep1_SPEC;
    impl crate::sealed::RegSpec for Basep1_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 0"]
    pub type Basep1 = crate::RegValueT<Basep1_SPEC>;

    impl Basep1 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep1 {
        #[inline(always)]
        fn default() -> Basep1 {
            <crate::RegValueT<Basep1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep2_SPEC;
    impl crate::sealed::RegSpec for Basep2_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 1"]
    pub type Basep2 = crate::RegValueT<Basep2_SPEC>;

    impl Basep2 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep2 {
        #[inline(always)]
        fn default() -> Basep2 {
            <crate::RegValueT<Basep2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep3_SPEC;
    impl crate::sealed::RegSpec for Basep3_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 1"]
    pub type Basep3 = crate::RegValueT<Basep3_SPEC>;

    impl Basep3 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep3 {
        #[inline(always)]
        fn default() -> Basep3 {
            <crate::RegValueT<Basep3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep4_SPEC;
    impl crate::sealed::RegSpec for Basep4_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 2"]
    pub type Basep4 = crate::RegValueT<Basep4_SPEC>;

    impl Basep4 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep4 {
        #[inline(always)]
        fn default() -> Basep4 {
            <crate::RegValueT<Basep4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep5_SPEC;
    impl crate::sealed::RegSpec for Basep5_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 2"]
    pub type Basep5 = crate::RegValueT<Basep5_SPEC>;

    impl Basep5 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep5_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep5_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep5 {
        #[inline(always)]
        fn default() -> Basep5 {
            <crate::RegValueT<Basep5_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep6_SPEC;
    impl crate::sealed::RegSpec for Basep6_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 3"]
    pub type Basep6 = crate::RegValueT<Basep6_SPEC>;

    impl Basep6 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep6_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep6_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep6 {
        #[inline(always)]
        fn default() -> Basep6 {
            <crate::RegValueT<Basep6_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep7_SPEC;
    impl crate::sealed::RegSpec for Basep7_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 3"]
    pub type Basep7 = crate::RegValueT<Basep7_SPEC>;

    impl Basep7 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep7_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep7_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep7 {
        #[inline(always)]
        fn default() -> Basep7 {
            <crate::RegValueT<Basep7_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep8_SPEC;
    impl crate::sealed::RegSpec for Basep8_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 4"]
    pub type Basep8 = crate::RegValueT<Basep8_SPEC>;

    impl Basep8 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep8_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep8_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep8 {
        #[inline(always)]
        fn default() -> Basep8 {
            <crate::RegValueT<Basep8_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep9_SPEC;
    impl crate::sealed::RegSpec for Basep9_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 4"]
    pub type Basep9 = crate::RegValueT<Basep9_SPEC>;

    impl Basep9 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep9_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep9_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep9 {
        #[inline(always)]
        fn default() -> Basep9 {
            <crate::RegValueT<Basep9_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep10_SPEC;
    impl crate::sealed::RegSpec for Basep10_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 5"]
    pub type Basep10 = crate::RegValueT<Basep10_SPEC>;

    impl Basep10 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep10_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep10_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep10 {
        #[inline(always)]
        fn default() -> Basep10 {
            <crate::RegValueT<Basep10_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep11_SPEC;
    impl crate::sealed::RegSpec for Basep11_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 5"]
    pub type Basep11 = crate::RegValueT<Basep11_SPEC>;

    impl Basep11 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep11_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep11_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep11 {
        #[inline(always)]
        fn default() -> Basep11 {
            <crate::RegValueT<Basep11_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep12_SPEC;
    impl crate::sealed::RegSpec for Basep12_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 6"]
    pub type Basep12 = crate::RegValueT<Basep12_SPEC>;

    impl Basep12 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep12_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep12_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep12 {
        #[inline(always)]
        fn default() -> Basep12 {
            <crate::RegValueT<Basep12_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep13_SPEC;
    impl crate::sealed::RegSpec for Basep13_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 6"]
    pub type Basep13 = crate::RegValueT<Basep13_SPEC>;

    impl Basep13 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep13_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep13_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep13 {
        #[inline(always)]
        fn default() -> Basep13 {
            <crate::RegValueT<Basep13_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep14_SPEC;
    impl crate::sealed::RegSpec for Basep14_SPEC {
        type DataType = u32;
    }

    #[doc = "Lower 32 bits of the base pointer for region index 7"]
    pub type Basep14 = crate::RegValueT<Basep14_SPEC>;

    impl Basep14 {
        #[doc = "The low word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep14_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep14_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep14 {
        #[inline(always)]
        fn default() -> Basep14 {
            <crate::RegValueT<Basep14_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Basep15_SPEC;
    impl crate::sealed::RegSpec for Basep15_SPEC {
        type DataType = u32;
    }

    #[doc = "Upper 32-bits of the base pointer for region index 7"]
    pub type Basep15 = crate::RegValueT<Basep15_SPEC>;

    impl Basep15 {
        #[doc = "The high word of the 64-bit address"]
        #[inline(always)]
        pub fn addr_word(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Basep15_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Basep15_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Basep15 {
        #[inline(always)]
        fn default() -> Basep15 {
            <crate::RegValueT<Basep15_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Page PMU"]
#[non_exhaustive]
pub struct _PagePmu10;

#[doc = "Page PMU"]
pub type PagePmu10 = &'static _PagePmu10;

unsafe impl ::core::marker::Sync for _PagePmu10 {}
impl _PagePmu10 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "PMU master control register"]
    #[inline(always)]
    pub const fn pmcr(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Count-enable set register"]
    #[inline(always)]
    pub const fn pmcntenset(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmcntenset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmcntenset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Count-enable clear register"]
    #[inline(always)]
    pub const fn pmcntenclr(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmcntenclr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmcntenclr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
            )
        }
    }

    #[doc = "Overflow-flag status set register"]
    #[inline(always)]
    pub const fn pmovsset(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmovsset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmovsset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(140usize),
            )
        }
    }

    #[doc = "Overflow-flag status clear register"]
    #[inline(always)]
    pub const fn pmovsclr(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmovsclr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmovsclr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(144usize),
            )
        }
    }

    #[doc = "Interrupt-enable set register"]
    #[inline(always)]
    pub const fn pmintset(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmintset_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmintset_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(148usize),
            )
        }
    }

    #[doc = "Interrupt-enable clear register"]
    #[inline(always)]
    pub const fn pmintclr(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::Pmintclr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::Pmintclr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(152usize),
            )
        }
    }

    #[doc = "Performance-monitor cycle count low register"]
    #[inline(always)]
    pub const fn pmccntr_lo(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::PmccntrLo_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::PmccntrLo_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(160usize),
            )
        }
    }

    #[doc = "Performance-monitor cycle count high register"]
    #[inline(always)]
    pub const fn pmccntr_hi(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::PmccntrHi_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::PmccntrHi_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(164usize),
            )
        }
    }

    #[doc = "Set start/stop event on the cycle counter."]
    #[inline(always)]
    pub const fn pmccntr_cfg(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::PmccntrCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::PmccntrCfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(168usize),
            )
        }
    }

    #[doc = "Set which AXI channel monitor"]
    #[inline(always)]
    pub const fn pmcaxi_chan(
        &self,
    ) -> &'static crate::common::Reg<page_pmu_1_0::PmcaxiChan_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<page_pmu_1_0::PmcaxiChan_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(172usize),
            )
        }
    }

    #[doc = "Performance monitor event counters"]
    #[inline(always)]
    pub const fn pmu_evcntr(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<page_pmu_1_0::PmuEvcntr_SPEC, crate::common::W>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x200usize))
        }
    }

    #[doc = "Performance monitor event type control counters"]
    #[inline(always)]
    pub const fn pmu_entyper(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<page_pmu_1_0::PmuEntyper_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x280usize))
        }
    }
}

unsafe impl AsPtr for _PagePmu10 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod page_pmu_1_0 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmcr_SPEC;
    impl crate::sealed::RegSpec for Pmcr_SPEC {
        type DataType = u32;
    }

    #[doc = "PMU master control register"]
    pub type Pmcr = crate::RegValueT<Pmcr_SPEC>;

    impl Pmcr {
        #[doc = "Enable counter.\n\nThis is the master switch. When the switch is disabled, the PMU is always off."]
        #[inline(always)]
        pub fn cnt_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmcr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Pmcr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Reset event counter.\n\nWriting a 1 to this field resets all event counters. If any counter is active, it will continue counting after reset. This register bit always reads a 0."]
        #[inline(always)]
        pub fn event_cnt_rst(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmcr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Pmcr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Reset cycle counter.\n\nWriting a 1 to this register resets the cycle counter. If the cycle counter is active, it will continue counting after reset. This register bit always reads a 0."]
        #[inline(always)]
        pub fn cycle_cnt_rst(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmcr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Pmcr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "PMU can be enabled/disabled by command stream operation NPU_OP_PMU_MASK"]
        #[inline(always)]
        pub fn mask_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmcr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Pmcr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Number of event counters available for performance measurement"]
        #[inline(always)]
        pub fn num_event_cnt(
            self,
        ) -> crate::common::RegisterField<11, 0x1f, 1, 0, u8, u8, Pmcr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<11,0x1f,1,0,u8,u8,Pmcr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmcr {
        #[inline(always)]
        fn default() -> Pmcr {
            <crate::RegValueT<Pmcr_SPEC> as RegisterValue<_>>::new(8192)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmcntenset_SPEC;
    impl crate::sealed::RegSpec for Pmcntenset_SPEC {
        type DataType = u32;
    }

    #[doc = "Count-enable set register"]
    pub type Pmcntenset = crate::RegValueT<Pmcntenset_SPEC>;

    impl Pmcntenset {
        #[doc = "Event-counter enable bit for PMU_EVCNTRn, where n=0.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it enables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmcntenset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmcntenset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter enable bit for PMU_EVCNTRn, where n=1.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it enables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmcntenset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmcntenset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter enable bit for PMU_EVCNTRn, where n=2.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it enables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmcntenset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmcntenset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter enable bit for PMU_EVCNTRn, where n=3.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it enables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmcntenset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmcntenset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PMCCNTR enable bit.\n\nEnables the dedicated cycle counter, PMCCNTR.\n\n0 (default) When read, it means the cycle counter is disabled. When written, it has no effect.\n1 When read, it means the cycle counter is enabled. When written, it enables the cycle counter."]
        #[inline(always)]
        pub fn cycle_cnt(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Pmcntenset_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,Pmcntenset_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmcntenset {
        #[inline(always)]
        fn default() -> Pmcntenset {
            <crate::RegValueT<Pmcntenset_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmcntenclr_SPEC;
    impl crate::sealed::RegSpec for Pmcntenclr_SPEC {
        type DataType = u32;
    }

    #[doc = "Count-enable clear register"]
    pub type Pmcntenclr = crate::RegValueT<Pmcntenclr_SPEC>;

    impl Pmcntenclr {
        #[doc = "Event-counter disable bit for PMU_EVCNTRn, where n=0.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it disables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmcntenclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmcntenclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter disable bit for PMU_EVCNTRn, where n=1.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it disables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmcntenclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmcntenclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter disable bit for PMU_EVCNTRn, where n=2.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it disables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmcntenclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmcntenclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter disable bit for PMU_EVCNTRn, where n=3.\n\n0 (default) When read, it means that PMU_EVCNTRn is disabled. When written, it has no effect.\n1 When read, it means that PMU_EVCNTRn event counter is enabled. When written, it disables PMU_EVCNTRn."]
        #[inline(always)]
        pub fn event_cnt_3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmcntenclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmcntenclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PMCCNTR disable bit.\n\nDisables the dedicated cycle counter, PMCCNTR.\n\n0 (default) When read, it means the cycle counter is disabled. When written, it has no effect.\n1 When read, it means the cycle counter is enabled. When written, it disables the cycle counter."]
        #[inline(always)]
        pub fn cycle_cnt(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Pmcntenclr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,Pmcntenclr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmcntenclr {
        #[inline(always)]
        fn default() -> Pmcntenclr {
            <crate::RegValueT<Pmcntenclr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmovsset_SPEC;
    impl crate::sealed::RegSpec for Pmovsset_SPEC {
        type DataType = u32;
    }

    #[doc = "Overflow-flag status set register"]
    pub type Pmovsset = crate::RegValueT<Pmovsset_SPEC>;

    impl Pmovsset {
        #[doc = "Event-counter overflow set bit for PMU_EVCNTR0.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it sets the overflow bit to 1."]
        #[inline(always)]
        pub fn event_cnt_0_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmovsset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmovsset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow set bit for PMU_EVCNTR1.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it sets the overflow bit to 1."]
        #[inline(always)]
        pub fn event_cnt_1_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmovsset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmovsset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow set bit for PMU_EVCNTR2.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it sets the overflow bit to 1."]
        #[inline(always)]
        pub fn event_cnt_2_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmovsset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmovsset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow set bit for PMU_EVCNTR3.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it sets the overflow bit to 1."]
        #[inline(always)]
        pub fn event_cnt_3_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmovsset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmovsset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Set PMCCNTR overflow"]
        #[inline(always)]
        pub fn cycle_cnt_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Pmovsset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Pmovsset_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmovsset {
        #[inline(always)]
        fn default() -> Pmovsset {
            <crate::RegValueT<Pmovsset_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmovsclr_SPEC;
    impl crate::sealed::RegSpec for Pmovsclr_SPEC {
        type DataType = u32;
    }

    #[doc = "Overflow-flag status clear register"]
    pub type Pmovsclr = crate::RegValueT<Pmovsclr_SPEC>;

    impl Pmovsclr {
        #[doc = "Event-counter overflow clear bit for PMU_EVCNTR0.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it clears the overflow bit to 0."]
        #[inline(always)]
        pub fn event_cnt_0_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmovsclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmovsclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow clear bit for PMU_EVCNTR1.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it clears the overflow bit to 0."]
        #[inline(always)]
        pub fn event_cnt_1_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmovsclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmovsclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow clear bit for PMU_EVCNTR2.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it clears the overflow bit to 0."]
        #[inline(always)]
        pub fn event_cnt_2_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmovsclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmovsclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow clear bit for PMU_EVCNTR3.\n\n0 (default) When read, it means the cycle counter has not overflowed. When written, it has no effect.\n1 When read, it means the cycle counter has overflowed. When written, it clears the overflow bit to 0."]
        #[inline(always)]
        pub fn event_cnt_3_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmovsclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmovsclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Clear PMCCNTR overflow"]
        #[inline(always)]
        pub fn cycle_cnt_ovf(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Pmovsclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Pmovsclr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmovsclr {
        #[inline(always)]
        fn default() -> Pmovsclr {
            <crate::RegValueT<Pmovsclr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmintset_SPEC;
    impl crate::sealed::RegSpec for Pmintset_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt-enable set register"]
    pub type Pmintset = crate::RegValueT<Pmintset_SPEC>;

    impl Pmintset {
        #[doc = "Event-counter overflow interrupt-request enable bit for PMU_EVCNTR0\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it enables theinterrupt request."]
        #[inline(always)]
        pub fn event_cnt_0_int(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmintset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmintset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow interrupt-request enable bit for PMU_EVCNTR1\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it enables theinterrupt request."]
        #[inline(always)]
        pub fn event_cnt_1_int(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmintset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmintset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow interrupt-request enable bit for PMU_EVCNTR2\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it enables theinterrupt request."]
        #[inline(always)]
        pub fn event_cnt_2_int(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmintset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmintset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow interrupt-request enable bit for PMU_EVCNTR3\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it enables theinterrupt request."]
        #[inline(always)]
        pub fn event_cnt_3_int(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmintset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmintset_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PMCCNTR overflow interrupt-request enable bit\n0 (default) When read, it means the cycle-counter overflow interrupt request is disabled. When written, it has no effect.\n1 When read, it means the cycle-counter overflow interrupt request is enabled. When written, it enables the cycle count overflow interrupt request."]
        #[inline(always)]
        pub fn cycle_cnt_int(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Pmintset_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Pmintset_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmintset {
        #[inline(always)]
        fn default() -> Pmintset {
            <crate::RegValueT<Pmintset_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmintclr_SPEC;
    impl crate::sealed::RegSpec for Pmintclr_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt-enable clear register"]
    pub type Pmintclr = crate::RegValueT<Pmintclr_SPEC>;

    impl Pmintclr {
        #[doc = "Event-counter overflow interrupt-request disable bit for PMU_EVCNTR0\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it disables the interrupt request."]
        #[inline(always)]
        pub fn event_cnt_0_int(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmintclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmintclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow interrupt-request disable bit for PMU_EVCNTR1\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it disables the interrupt request."]
        #[inline(always)]
        pub fn event_cnt_1_int(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmintclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmintclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow interrupt-request disable bit for PMU_EVCNTR2\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it disables the interrupt request."]
        #[inline(always)]
        pub fn event_cnt_2_int(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmintclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmintclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Event-counter overflow interrupt-request disable bit for PMU_EVCNTR3\n0 (default) When read, it means that the event-counter interrupt request is disabled. When written, it has no effect.\n1 When read, it means that the event-counter interrupt request is enabled. When written, it disables the interrupt request."]
        #[inline(always)]
        pub fn event_cnt_3_int(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmintclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmintclr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PMCCNTR overflow interrupt-request disable bit\n0 (default) When read, it means the cycle-counter overflow interrupt request is disabled. When written, it has no effect.\n1 When read, it means the cycle-counter overflow interrupt request is enabled. When written, it disables the cycle count overflow interrupt request."]
        #[inline(always)]
        pub fn cycle_cnt_int(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Pmintclr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Pmintclr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmintclr {
        #[inline(always)]
        fn default() -> Pmintclr {
            <crate::RegValueT<Pmintclr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PmccntrLo_SPEC;
    impl crate::sealed::RegSpec for PmccntrLo_SPEC {
        type DataType = u32;
    }

    #[doc = "Performance-monitor cycle count low register"]
    pub type PmccntrLo = crate::RegValueT<PmccntrLo_SPEC>;

    impl PmccntrLo {
        #[doc = "Performance-monitor cycle count low register.\nThis represents the lower 32 bits of the dedicated 48-bit cycle counter, PMCCNTR."]
        #[inline(always)]
        pub fn cycle_cnt_lo(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PmccntrLo_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                PmccntrLo_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PmccntrLo {
        #[inline(always)]
        fn default() -> PmccntrLo {
            <crate::RegValueT<PmccntrLo_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PmccntrHi_SPEC;
    impl crate::sealed::RegSpec for PmccntrHi_SPEC {
        type DataType = u32;
    }

    #[doc = "Performance-monitor cycle count high register"]
    pub type PmccntrHi = crate::RegValueT<PmccntrHi_SPEC>;

    impl PmccntrHi {
        #[doc = "Performance-monitor cycle count high register.\nThis represents the higher 16 bits of the dedicated 48-bit cycle counter, PMCCNTR."]
        #[inline(always)]
        pub fn cycle_cnt_hi(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            PmccntrHi_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                PmccntrHi_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PmccntrHi {
        #[inline(always)]
        fn default() -> PmccntrHi {
            <crate::RegValueT<PmccntrHi_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PmccntrCfg_SPEC;
    impl crate::sealed::RegSpec for PmccntrCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Set start/stop event on the cycle counter."]
    pub type PmccntrCfg = crate::RegValueT<PmccntrCfg_SPEC>;

    impl PmccntrCfg {
        #[doc = "Cycle counter start event"]
        #[inline(always)]
        pub fn cycle_cnt_cfg_start(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            PmccntrCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PmccntrCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Cycle counter stop event"]
        #[inline(always)]
        pub fn cycle_cnt_cfg_stop(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3ff,
            1,
            0,
            u16,
            u16,
            PmccntrCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PmccntrCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PmccntrCfg {
        #[inline(always)]
        fn default() -> PmccntrCfg {
            <crate::RegValueT<PmccntrCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PmcaxiChan_SPEC;
    impl crate::sealed::RegSpec for PmcaxiChan_SPEC {
        type DataType = u32;
    }

    #[doc = "Set which AXI channel monitor"]
    pub type PmcaxiChan = crate::RegValueT<PmcaxiChan_SPEC>;

    impl PmcaxiChan {
        #[doc = "Specify the type of traffic for bandwidth or latency measurements (Read: 0=command traffic, 1=IFM traffic, 2=Weight traffic, 3=Scale+Bias, 4=Mem2Mem traffic - read direction; Write: 8=OFM traffic, 9=Mem2Mem traffic - write direction)"]
        #[inline(always)]
        pub fn ch_sel(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, PmcaxiChan_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,PmcaxiChan_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Select AXI counter to monitor for latency measurements (0=AXI0 counter0, 1=AXI0 counter1, 2=AXI1 counter 2, 3=AXI1 counter3)"]
        #[inline(always)]
        pub fn axi_cnt_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, PmcaxiChan_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,PmcaxiChan_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable bandwidth channel selector: 0=AXI bw events measured for all channels, 1=AXI bw events measured for channel specified by CH_SEL"]
        #[inline(always)]
        pub fn bw_ch_sel_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, PmcaxiChan_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,PmcaxiChan_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PmcaxiChan {
        #[inline(always)]
        fn default() -> PmcaxiChan {
            <crate::RegValueT<PmcaxiChan_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PmuEvcntr_SPEC;
    impl crate::sealed::RegSpec for PmuEvcntr_SPEC {
        type DataType = u32;
    }

    #[doc = "Performance monitor event counters"]
    pub type PmuEvcntr = crate::RegValueT<PmuEvcntr_SPEC>;

    impl PmuEvcntr {
        #[doc = "Performance-monitor event counters.\nPMU_EVCNTR\\[k\\]: these are the four 32-bit performance counters (k=0-3)."]
        #[inline(always)]
        pub fn pmu_evcntr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PmuEvcntr_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                PmuEvcntr_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PmuEvcntr {
        #[inline(always)]
        fn default() -> PmuEvcntr {
            <crate::RegValueT<PmuEvcntr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PmuEntyper_SPEC;
    impl crate::sealed::RegSpec for PmuEntyper_SPEC {
        type DataType = u32;
    }

    #[doc = "Performance monitor event type control counters"]
    pub type PmuEntyper = crate::RegValueT<PmuEntyper_SPEC>;

    impl PmuEntyper {
        #[doc = "Event type:\n0x00 (default) no_event No event counted (the event never occurs)\n0x11-0x5b - -\n0x80 axi0_rd_trans_accepted AXI-0 read transfer accepted, arready & arvalid (number of read transfers)\n0x81 - -\n0x82 axi0_rd_data_beat_received AXI-0, rready & rvalid (read bandwidth)\n0x83 axi0_rd_tran_req_stalled AXI-0, arvalid & ~arready (read stalls due memory system)\n0x84 axi0_wr_trans_accepted AXI0, awready & awvalid (number write transfers)\n0x85-0x86 - -\n0x87 axi0_wr_data_beat_written AXI-0, wvalid wready (write bandwidth)\n0x88 axi0_wr_tran_req_stalled AXI-0, awvalid & ~awready (write transfer stalls due to memory system)\n0x89 axi0_wr_data_beat_stalled AXI-0, wvalid & ~wready (write beat stalls due to memory system)\n0x8a-0x8b - -\n0x8c axi0_enabled_cycles AXI-0, aclken_input (memory system frequency)\n0x8d - -\n0x8e axi0_rd_stall_limit AXI-0, check if read stalled due to AXI counter limit reached\n0x8f axi0_wr_stall_limit AXI-0, check if write stalled due to AXI counter limit reached\n0x180 axi1_rd_trans_accepted AXI-1 read transfer accepted, arready & arvalid (number of read transfers)\n0x181 - -\n0x182 axi1_rd_data_beat_received AXI-1, rready & rvalid (read bandwidth)\n0x183 axi1_rd_tran_req_stalled AXI-1, arvalid & ~arready (read stalls due memory system)\n0x184 axi1_wr_trans_accepted AXI-1, awready & awvalid (number write transfers)\n0x185-0x186 - -\n0x187 axi1_wr_data_beat_written AXI-1, wvalid & wready (write bandwidth)\n0x188 axi1_wr_tran_req_stalled AXI-1, awvalid & ~awready (write transfer stalls due to memory system)\n0x189 axi1_wr_data_beat_stalled AXI-1, wvalid & ~wready (write beat stalls due to memory system)\n0x18a-0x18b - -\n0x18c axi1_enabled_cycles AXI-1, aclken_input (memory system frequency)\n0x18d - -\n0x18e axi1_rd_stall_limit AXI-1, check if read stalled due to AXI counter limit reached\n0x18f axi1_wr_stall_limit AXI-1, check if write stalled due to AXI counter limit reached\n0xa0 axi_latency_any Any latency; measures the total number of transactions for the specified ID and interface\n0xa1 axi_latency_32 Latency was >= 32 cycles\n0xa2 axi_latency_64 Latency was >= 64 cycles\n0xa3 axi_latency_128 Latency was >= 128 cycles\n0xa4 axi_latency_256 Latency was >= 256 cycles\n0xa5 axi_latency_512 Latency was >= 512 cycles\n0xa6 axi_latency_1024 Latency was >= 1024 cycles"]
        #[inline(always)]
        pub fn ev_type(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            PmuEntyper_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                PmuEntyper_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PmuEntyper {
        #[inline(always)]
        fn default() -> PmuEntyper {
            <crate::RegValueT<PmuEntyper_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Page ID and Component ID"]
#[non_exhaustive]
pub struct _PageId10;

#[doc = "Page ID and Component ID"]
pub type PageId10 = &'static _PageId10;

unsafe impl ::core::marker::Sync for _PageId10 {}
impl _PageId10 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Peripheral ID byte 4 (Arm = code 4)"]
    #[inline(always)]
    pub const fn pid4(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(208usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn pid5(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid5_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid5_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(212usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn pid6(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid6_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid6_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(216usize),
            )
        }
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn pid7(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid7_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid7_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(220usize),
            )
        }
    }

    #[doc = "Peripheral ID byte 0.  This is bits\\[7 downto 0\\] of the part number."]
    #[inline(always)]
    pub const fn pid0(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(224usize),
            )
        }
    }

    #[doc = "Peripheral ID byte 1. This is bits\\[11 downto 8\\] of the part number in bits\\[3 downto 0\\], and bits\\[3 downto 0\\] of the Arm ID in bits\\[7 downto 4\\]."]
    #[inline(always)]
    pub const fn pid1(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(228usize),
            )
        }
    }

    #[doc = "Peripheral ID byte 2. This is bits\\[6 downto 4\\] of the Arm ID in bits\\[2 downto 0\\], and bit 3 indicates format B."]
    #[inline(always)]
    pub const fn pid2(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(232usize),
            )
        }
    }

    #[doc = "Peripheral ID byte 3"]
    #[inline(always)]
    pub const fn pid3(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Pid3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Pid3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(236usize),
            )
        }
    }

    #[doc = "Component ID byte 0"]
    #[inline(always)]
    pub const fn cid0(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Cid0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Cid0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(240usize),
            )
        }
    }

    #[doc = "Component ID byte 1"]
    #[inline(always)]
    pub const fn cid1(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Cid1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Cid1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(244usize),
            )
        }
    }

    #[doc = "Component ID byte 2"]
    #[inline(always)]
    pub const fn cid2(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Cid2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Cid2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(248usize),
            )
        }
    }

    #[doc = "Component ID byte 3"]
    #[inline(always)]
    pub const fn cid3(
        &self,
    ) -> &'static crate::common::Reg<page_id_1_0::Cid3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<page_id_1_0::Cid3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(252usize),
            )
        }
    }
}

unsafe impl AsPtr for _PageId10 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod page_id_1_0 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid4_SPEC;
    impl crate::sealed::RegSpec for Pid4_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID byte 4 (Arm = code 4)"]
    pub type Pid4 = crate::RegValueT<Pid4_SPEC>;

    impl Pid4 {
        #[doc = "Byte 4 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid4(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid4_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid4_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid4 {
        #[inline(always)]
        fn default() -> Pid4 {
            <crate::RegValueT<Pid4_SPEC> as RegisterValue<_>>::new(4)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid5_SPEC;
    impl crate::sealed::RegSpec for Pid5_SPEC {
        type DataType = u32;
    }

    #[doc = "N/A"]
    pub type Pid5 = crate::RegValueT<Pid5_SPEC>;

    impl Pid5 {
        #[doc = "Byte 5 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid5(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid5_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid5_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid5 {
        #[inline(always)]
        fn default() -> Pid5 {
            <crate::RegValueT<Pid5_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid6_SPEC;
    impl crate::sealed::RegSpec for Pid6_SPEC {
        type DataType = u32;
    }

    #[doc = "N/A"]
    pub type Pid6 = crate::RegValueT<Pid6_SPEC>;

    impl Pid6 {
        #[doc = "Byte 6 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid6(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid6_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid6_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid6 {
        #[inline(always)]
        fn default() -> Pid6 {
            <crate::RegValueT<Pid6_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid7_SPEC;
    impl crate::sealed::RegSpec for Pid7_SPEC {
        type DataType = u32;
    }

    #[doc = "N/A"]
    pub type Pid7 = crate::RegValueT<Pid7_SPEC>;

    impl Pid7 {
        #[doc = "Byte 7 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid7(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid7_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid7_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid7 {
        #[inline(always)]
        fn default() -> Pid7 {
            <crate::RegValueT<Pid7_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid0_SPEC;
    impl crate::sealed::RegSpec for Pid0_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID byte 0.  This is bits\\[7 downto 0\\] of the part number."]
    pub type Pid0 = crate::RegValueT<Pid0_SPEC>;

    impl Pid0 {
        #[doc = "Byte 0 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid0(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid0 {
        #[inline(always)]
        fn default() -> Pid0 {
            <crate::RegValueT<Pid0_SPEC> as RegisterValue<_>>::new(128)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid1_SPEC;
    impl crate::sealed::RegSpec for Pid1_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID byte 1. This is bits\\[11 downto 8\\] of the part number in bits\\[3 downto 0\\], and bits\\[3 downto 0\\] of the Arm ID in bits\\[7 downto 4\\]."]
    pub type Pid1 = crate::RegValueT<Pid1_SPEC>;

    impl Pid1 {
        #[doc = "Byte 1 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid1(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid1 {
        #[inline(always)]
        fn default() -> Pid1 {
            <crate::RegValueT<Pid1_SPEC> as RegisterValue<_>>::new(181)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid2_SPEC;
    impl crate::sealed::RegSpec for Pid2_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID byte 2. This is bits\\[6 downto 4\\] of the Arm ID in bits\\[2 downto 0\\], and bit 3 indicates format B."]
    pub type Pid2 = crate::RegValueT<Pid2_SPEC>;

    impl Pid2 {
        #[doc = "Byte 2 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid2(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid2 {
        #[inline(always)]
        fn default() -> Pid2 {
            <crate::RegValueT<Pid2_SPEC> as RegisterValue<_>>::new(11)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid3_SPEC;
    impl crate::sealed::RegSpec for Pid3_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID byte 3"]
    pub type Pid3 = crate::RegValueT<Pid3_SPEC>;

    impl Pid3 {
        #[doc = "Byte 3 of the Peripheral ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn pid3(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pid3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Pid3_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid3 {
        #[inline(always)]
        fn default() -> Pid3 {
            <crate::RegValueT<Pid3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cid0_SPEC;
    impl crate::sealed::RegSpec for Cid0_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID byte 0"]
    pub type Cid0 = crate::RegValueT<Cid0_SPEC>;

    impl Cid0 {
        #[doc = "Byte 0 of the Component ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn cid0(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cid0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Cid0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cid0 {
        #[inline(always)]
        fn default() -> Cid0 {
            <crate::RegValueT<Cid0_SPEC> as RegisterValue<_>>::new(13)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cid1_SPEC;
    impl crate::sealed::RegSpec for Cid1_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID byte 1"]
    pub type Cid1 = crate::RegValueT<Cid1_SPEC>;

    impl Cid1 {
        #[doc = "Byte 1 of the Component ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn cid1(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cid1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Cid1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cid1 {
        #[inline(always)]
        fn default() -> Cid1 {
            <crate::RegValueT<Cid1_SPEC> as RegisterValue<_>>::new(240)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cid2_SPEC;
    impl crate::sealed::RegSpec for Cid2_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID byte 2"]
    pub type Cid2 = crate::RegValueT<Cid2_SPEC>;

    impl Cid2 {
        #[doc = "Byte 2 of the Component ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn cid2(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cid2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Cid2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cid2 {
        #[inline(always)]
        fn default() -> Cid2 {
            <crate::RegValueT<Cid2_SPEC> as RegisterValue<_>>::new(5)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cid3_SPEC;
    impl crate::sealed::RegSpec for Cid3_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID byte 3"]
    pub type Cid3 = crate::RegValueT<Cid3_SPEC>;

    impl Cid3 {
        #[doc = "Byte 3 of the Component ID (Lower 8 bits valid)"]
        #[inline(always)]
        pub fn cid3(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cid3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Cid3_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cid3 {
        #[inline(always)]
        fn default() -> Cid3 {
            <crate::RegValueT<Cid3_SPEC> as RegisterValue<_>>::new(177)
        }
    }
}

#[doc = "System configuration settings"]
#[non_exhaustive]
pub struct _Mxu55Ctl10;

#[doc = "System configuration settings"]
pub type Mxu55Ctl10 = &'static _Mxu55Ctl10;

unsafe impl ::core::marker::Sync for _Mxu55Ctl10 {}
impl _Mxu55Ctl10 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Initial settings"]
    #[inline(always)]
    pub const fn rot_init(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ctl_1_0::RotInit_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ctl_1_0::RotInit_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "ACG Configuration of ARMU55 Bridge"]
    #[inline(always)]
    pub const fn acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ctl_1_0::AcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ctl_1_0::AcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _Mxu55Ctl10 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod mxu55_ctl_1_0 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotInit_SPEC;
    impl crate::sealed::RegSpec for RotInit_SPEC {
        type DataType = u32;
    }

    #[doc = "Initial settings"]
    pub type RotInit = crate::RegValueT<RotInit_SPEC>;

    impl RotInit {
        #[doc = "Initial privilege level after power-up.\n0 = User\n1 = Privileged"]
        #[inline(always)]
        pub fn privilege_level(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, RotInit_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,RotInit_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Initial security level after power-up.\n0 = Secure\n1 = Non-secure"]
        #[inline(always)]
        pub fn security_level(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, RotInit_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,RotInit_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RotInit {
        #[inline(always)]
        fn default() -> RotInit {
            <crate::RegValueT<RotInit_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AcgCtl_SPEC;
    impl crate::sealed::RegSpec for AcgCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "ACG Configuration of ARMU55 Bridge"]
    pub type AcgCtl = crate::RegValueT<AcgCtl_SPEC>;

    impl AcgCtl {
        #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
        #[inline(always)]
        pub fn cfg_gate_resp(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, AcgCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,AcgCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AcgCtl {
        #[inline(always)]
        fn default() -> AcgCtl {
            <crate::RegValueT<AcgCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Power Policy Unit Registers for System RAM"]
#[non_exhaustive]
pub struct _Mxu55Ppu;

#[doc = "Power Policy Unit Registers for System RAM"]
pub type Mxu55Ppu = &'static _Mxu55Ppu;

unsafe impl ::core::marker::Sync for _Mxu55Ppu {}
impl _Mxu55Ppu {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Power Policy Register"]
    #[inline(always)]
    pub const fn pwpr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pwpr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pwpr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Power Mode Emulation Register"]
    #[inline(always)]
    pub const fn pmer(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pmer_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pmer_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Power Status Register"]
    #[inline(always)]
    pub const fn pwsr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pwsr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pwsr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Device Interface Input Current Status Register"]
    #[inline(always)]
    pub const fn disr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Disr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Disr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Miscellaneous Input Current Status Register"]
    #[inline(always)]
    pub const fn misr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Misr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Misr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Stored Status Register"]
    #[inline(always)]
    pub const fn stsr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Stsr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Stsr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Unlock register"]
    #[inline(always)]
    pub const fn unlk(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Unlk_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Unlk_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Power Configuration Register"]
    #[inline(always)]
    pub const fn pwcr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pwcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pwcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Power Mode Transition Configuration Register"]
    #[inline(always)]
    pub const fn ptcr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Ptcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Ptcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Interrupt Mask Register"]
    #[inline(always)]
    pub const fn imr(&self) -> &'static crate::common::Reg<mxu55_ppu::Imr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Imr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Additional Interrupt Mask Register"]
    #[inline(always)]
    pub const fn aimr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Aimr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Aimr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Interrupt Status Register"]
    #[inline(always)]
    pub const fn isr(&self) -> &'static crate::common::Reg<mxu55_ppu::Isr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Isr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Additional Interrupt Status Register"]
    #[inline(always)]
    pub const fn aisr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Aisr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Aisr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "Input Edge Sensitivity Register"]
    #[inline(always)]
    pub const fn iesr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Iesr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Iesr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Operating Mode Active Edge Sensitivity Register"]
    #[inline(always)]
    pub const fn opsr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Opsr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Opsr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Functional Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn funrr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Funrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Funrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Full Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn fulrr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Fulrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Fulrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "Memory Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn memrr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Memrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Memrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Power Mode Entry Delay Register 0"]
    #[inline(always)]
    pub const fn edtr0(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Edtr0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Edtr0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(352usize),
            )
        }
    }

    #[doc = "Power Mode Entry Delay Register 1"]
    #[inline(always)]
    pub const fn edtr1(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Edtr1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Edtr1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(356usize),
            )
        }
    }

    #[doc = "Device Control Delay Configuration Register 0"]
    #[inline(always)]
    pub const fn dcdr0(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Dcdr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Dcdr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(368usize),
            )
        }
    }

    #[doc = "Device Control Delay Configuration Register 1"]
    #[inline(always)]
    pub const fn dcdr1(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Dcdr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Dcdr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(372usize),
            )
        }
    }

    #[doc = "PPU Identification Register 0"]
    #[inline(always)]
    pub const fn idr0(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Idr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Idr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4016usize),
            )
        }
    }

    #[doc = "PPU Identification Register 1"]
    #[inline(always)]
    pub const fn idr1(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Idr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Idr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4020usize),
            )
        }
    }

    #[doc = "Implementation Identification Register"]
    #[inline(always)]
    pub const fn iidr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Iidr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Iidr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4040usize),
            )
        }
    }

    #[doc = "Architecture Identification Register"]
    #[inline(always)]
    pub const fn aidr(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Aidr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Aidr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4044usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID4)"]
    #[inline(always)]
    pub const fn pid4(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pid4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pid4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4048usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID0)"]
    #[inline(always)]
    pub const fn pid0(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pid0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pid0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4064usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID1)"]
    #[inline(always)]
    pub const fn pid1(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pid1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pid1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4068usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID2)"]
    #[inline(always)]
    pub const fn pid2(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pid2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pid2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4072usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID3)"]
    #[inline(always)]
    pub const fn pid3(
        &self,
    ) -> &'static crate::common::Reg<mxu55_ppu::Pid3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Pid3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4076usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID0)"]
    #[inline(always)]
    pub const fn id0(&self) -> &'static crate::common::Reg<mxu55_ppu::Id0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Id0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4080usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID1)"]
    #[inline(always)]
    pub const fn id1(&self) -> &'static crate::common::Reg<mxu55_ppu::Id1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Id1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4084usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID2)"]
    #[inline(always)]
    pub const fn id2(&self) -> &'static crate::common::Reg<mxu55_ppu::Id2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Id2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4088usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID3)"]
    #[inline(always)]
    pub const fn id3(&self) -> &'static crate::common::Reg<mxu55_ppu::Id3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mxu55_ppu::Id3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4092usize),
            )
        }
    }
}

unsafe impl AsPtr for _Mxu55Ppu {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod mxu55_ppu {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pwpr_SPEC;
    impl crate::sealed::RegSpec for Pwpr_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Policy Register"]
    pub type Pwpr = crate::RegValueT<Pwpr_SPEC>;

    impl Pwpr {
        #[doc = "Power mode policy.  When static power mode transitions are enabled, PWR_DYN_EN is set to 0, this is the target power mode for the PPU.  When dynamic power mode transitions are enabled, PWR_DYN_EN is set to 1, this is the minimum power mode for the PPU.\n\nThis PPU supports the following modes: OFF(0),  ON(8).  Do not use WARM_RST(9) or other unsupported modes."]
        #[inline(always)]
        pub fn pwr_policy(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pwpr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pwpr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Power mode dynamic transition enable.  When this bit is set to 1 dynamic transitions are enabled for power modes, allowing transitions to be initiated by changes on power mode DEVACTIVE inputs."]
        #[inline(always)]
        pub fn pwr_dyn_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Pwpr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8, 1, 0, Pwpr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn lock_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Pwpr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,Pwpr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_policy(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Pwpr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Pwpr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_dyn_en(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Pwpr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,Pwpr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pwpr {
        #[inline(always)]
        fn default() -> Pwpr {
            <crate::RegValueT<Pwpr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmer_SPEC;
    impl crate::sealed::RegSpec for Pmer_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Mode Emulation Register"]
    pub type Pmer = crate::RegValueT<Pmer_SPEC>;

    impl Pmer {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn emu_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmer_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Pmer_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Pmer {
        #[inline(always)]
        fn default() -> Pmer {
            <crate::RegValueT<Pmer_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pwsr_SPEC;
    impl crate::sealed::RegSpec for Pwsr_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Status Register"]
    pub type Pwsr = crate::RegValueT<Pwsr_SPEC>;

    impl Pwsr {
        #[doc = "Power mode status.  These bits reflect the current power mode of the PPU.  See PPU_PWPR.PWR_POLICY for power mode enumeration."]
        #[inline(always)]
        pub fn pwr_status(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pwsr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pwsr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Power mode dynamic transition status.  When set to 1 power mode dynamic transitions are enabled.  There might be a delay in dynamic transitions becoming active or inactive if the PPU is transitioning when PWR_DYN_EN is programmed."]
        #[inline(always)]
        pub fn pwr_dyn_status(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Pwsr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8, 1, 0, Pwsr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn lock_status(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Pwsr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<12, 1, 0, Pwsr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_status(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Pwsr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Pwsr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_dyn_status(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Pwsr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24, 1, 0, Pwsr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Pwsr {
        #[inline(always)]
        fn default() -> Pwsr {
            <crate::RegValueT<Pwsr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Disr_SPEC;
    impl crate::sealed::RegSpec for Disr_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Interface Input Current Status Register"]
    pub type Disr = crate::RegValueT<Disr_SPEC>;

    impl Disr {
        #[doc = "Status of the power mode DEVACTIVE inputs.\n\nThere is one bit for each device interface Q-Channel DEVQACTIVE.  For example, bit 0 is for Q-channel device 0 DEVQACTIVE.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
        #[inline(always)]
        pub fn pwr_devactive_status(
            self,
        ) -> crate::common::RegisterField<0, 0x7ff, 1, 0, u16, u16, Disr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x7ff,1,0,u16,u16,Disr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_devactive_status(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Disr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,Disr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Disr {
        #[inline(always)]
        fn default() -> Disr {
            <crate::RegValueT<Disr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Misr_SPEC;
    impl crate::sealed::RegSpec for Misr_SPEC {
        type DataType = u32;
    }

    #[doc = "Miscellaneous Input Current Status Register"]
    pub type Misr = crate::RegValueT<Misr_SPEC>;

    impl Misr {
        #[doc = "The status of the PCSMPACCEPT input."]
        #[inline(always)]
        pub fn pcsmpaccept_status(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Misr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0, 1, 0, Misr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Status of the device interface DEVACCEPT inputs.  \n\nThere is one bit for each device interface DEVQACCEPTn.  For example, bit 8 is for Q-Channel 0 DEVQACCEPTn and bit 9 for Q-Channel 1 DEVQACCEPTn.   Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
        #[inline(always)]
        pub fn devaccept_status(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Misr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Misr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Status of the device interface DEVDENY inputs.  \n\nThere is one bit for each device interface DEVQDENY.  For example, bit 16 is for Q-Channel 0 DEVQDENY, and bit 17 for Q-Channel 1 DEVQDENY.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
        #[inline(always)]
        pub fn devdeny_status(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Misr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,Misr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Misr {
        #[inline(always)]
        fn default() -> Misr {
            <crate::RegValueT<Misr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Stsr_SPEC;
    impl crate::sealed::RegSpec for Stsr_SPEC {
        type DataType = u32;
    }

    #[doc = "Stored Status Register"]
    pub type Stsr = crate::RegValueT<Stsr_SPEC>;

    impl Stsr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn stored_devdeny(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Stsr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Stsr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Stsr {
        #[inline(always)]
        fn default() -> Stsr {
            <crate::RegValueT<Stsr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Unlk_SPEC;
    impl crate::sealed::RegSpec for Unlk_SPEC {
        type DataType = u32;
    }

    #[doc = "Unlock register"]
    pub type Unlk = crate::RegValueT<Unlk_SPEC>;

    impl Unlk {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn unlock(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Unlk_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Unlk_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Unlk {
        #[inline(always)]
        fn default() -> Unlk {
            <crate::RegValueT<Unlk_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pwcr_SPEC;
    impl crate::sealed::RegSpec for Pwcr_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Configuration Register"]
    pub type Pwcr = crate::RegValueT<Pwcr_SPEC>;

    impl Pwcr {
        #[doc = "When set to 1 enables the device interface handshake for transitions.  All available bits are reset to 1. \n\nThere is one bit for each device interface channel.  For example, bit 0 is for Q-Channel 0, and bit 1 is for Q-Channel 1.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
        #[inline(always)]
        pub fn devreqen(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Pwcr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Pwcr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits enable the power mode DEVACTIVE inputs.  When a bit is to 1 the related DEVACTIVE input is enabled, when set to 0 it is disabled.  All available bits are reset to 1.  \n\nThere is one bit for each device interface Q-Channel DEVQACTIVE.  For example, bit 8 is for the Q-Channel 0 DEVQACTIVE, and bit 9 for the Q-Channel 1 DEVQACTIVE.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
        #[inline(always)]
        pub fn pwr_devactiveen(
            self,
        ) -> crate::common::RegisterField<8, 0x7ff, 1, 0, u16, u16, Pwcr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7ff,1,0,u16,u16,Pwcr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_devactiveen(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Pwcr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,Pwcr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pwcr {
        #[inline(always)]
        fn default() -> Pwcr {
            <crate::RegValueT<Pwcr_SPEC> as RegisterValue<_>>::new(1799)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ptcr_SPEC;
    impl crate::sealed::RegSpec for Ptcr_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Mode Transition Configuration Register"]
    pub type Ptcr = crate::RegValueT<Ptcr_SPEC>;

    impl Ptcr {
        #[doc = "Transition behavior between ON and WARM_RST.  This bit should not be modified when the PPU is in WARM_RST, or if the PPU is performing a transition, otherwise PPU behavior is UNPREDICTABLE.  \n0:  The PPU does not perform a device interface handshake when transitioning between ON and WARM_RST.  \n1:  The PPU performs a device interface handshake when transitioning between ON and WARM_RST.  This disables all Q-Channels for this transition."]
        #[inline(always)]
        pub fn warm_rst_devreqen(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Ptcr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Ptcr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dbg_recov_porst_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Ptcr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Ptcr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Ptcr {
        #[inline(always)]
        fn default() -> Ptcr {
            <crate::RegValueT<Ptcr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Imr_SPEC;
    impl crate::sealed::RegSpec for Imr_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt Mask Register"]
    pub type Imr = crate::RegValueT<Imr_SPEC>;

    impl Imr {
        #[doc = "Static full policy transition completion event mask."]
        #[inline(always)]
        pub fn sta_policy_trn_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Imr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Static transition acceptance event mask."]
        #[inline(always)]
        pub fn sta_accept_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Imr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Static transition denial event mask."]
        #[inline(always)]
        pub fn sta_deny_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Imr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn emu_accept_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Imr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3, 1, 0, Imr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn emu_deny_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Imr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4, 1, 0, Imr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn locked_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Imr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5, 1, 0, Imr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Imr {
        #[inline(always)]
        fn default() -> Imr {
            <crate::RegValueT<Imr_SPEC> as RegisterValue<_>>::new(2)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Aimr_SPEC;
    impl crate::sealed::RegSpec for Aimr_SPEC {
        type DataType = u32;
    }

    #[doc = "Additional Interrupt Mask Register"]
    pub type Aimr = crate::RegValueT<Aimr_SPEC>;

    impl Aimr {
        #[doc = "Unsupported Policy event mask."]
        #[inline(always)]
        pub fn unspt_policy_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Aimr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic transition acceptance event mask."]
        #[inline(always)]
        pub fn dyn_accept_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Aimr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic transition denial event mask."]
        #[inline(always)]
        pub fn dyn_deny_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Aimr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sta_policy_pwr_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Aimr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3, 1, 0, Aimr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sta_policy_op_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Aimr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4, 1, 0, Aimr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Aimr {
        #[inline(always)]
        fn default() -> Aimr {
            <crate::RegValueT<Aimr_SPEC> as RegisterValue<_>>::new(6)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr_SPEC;
    impl crate::sealed::RegSpec for Isr_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt Status Register"]
    pub type Isr = crate::RegValueT<Isr_SPEC>;

    impl Isr {
        #[doc = "Static full policy transition completion event status."]
        #[inline(always)]
        pub fn sta_policy_trn_irq(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Isr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Static transition acceptance event status."]
        #[inline(always)]
        pub fn sta_accept_irq(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Isr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Static transition denial event status."]
        #[inline(always)]
        pub fn sta_deny_irq(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Isr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn emu_accept_irq(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Isr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn emu_deny_irq(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Isr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn locked_irq(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Isr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Indicates there is an interrupt event pending in the Additional Interrupt Status Register (PPU_AISR)."]
        #[inline(always)]
        pub fn other_irq(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Isr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<7, 1, 0, Isr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn pwr_active_edge_irq(
            self,
        ) -> crate::common::RegisterField<8, 0x7ff, 1, 0, u16, u16, Isr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7ff,1,0,u16,u16,Isr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_active_edge_irq(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Isr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,Isr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Isr {
        #[inline(always)]
        fn default() -> Isr {
            <crate::RegValueT<Isr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Aisr_SPEC;
    impl crate::sealed::RegSpec for Aisr_SPEC {
        type DataType = u32;
    }

    #[doc = "Additional Interrupt Status Register"]
    pub type Aisr = crate::RegValueT<Aisr_SPEC>;

    impl Aisr {
        #[doc = "Unsupported Policy event status."]
        #[inline(always)]
        pub fn unspt_policy_irq(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Aisr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic transition acceptance event status."]
        #[inline(always)]
        pub fn dyn_accept_irq(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Aisr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic transition denial event status."]
        #[inline(always)]
        pub fn dyn_deny_irq(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Aisr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sta_policy_pwr_irq(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Aisr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sta_policy_op_irq(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Aisr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Aisr {
        #[inline(always)]
        fn default() -> Aisr {
            <crate::RegValueT<Aisr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iesr_SPEC;
    impl crate::sealed::RegSpec for Iesr_SPEC {
        type DataType = u32;
    }

    #[doc = "Input Edge Sensitivity Register"]
    pub type Iesr = crate::RegValueT<Iesr_SPEC>;

    impl Iesr {
        #[doc = "DEVACTIVE 0 edge sensitivity."]
        #[inline(always)]
        pub fn devactive00_edge(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive01_edge(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive02_edge(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive03_edge(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive04_edge(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive05_edge(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive06_edge(
            self,
        ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive07_edge(
            self,
        ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive08_edge(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive09_edge(
            self,
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive10_edge(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Iesr {
        #[inline(always)]
        fn default() -> Iesr {
            <crate::RegValueT<Iesr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opsr_SPEC;
    impl crate::sealed::RegSpec for Opsr_SPEC {
        type DataType = u32;
    }

    #[doc = "Operating Mode Active Edge Sensitivity Register"]
    pub type Opsr = crate::RegValueT<Opsr_SPEC>;

    impl Opsr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive16_edge(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive17_edge(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive18_edge(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive19_edge(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive20_edge(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive21_edge(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive22_edge(
            self,
        ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn devactive23_edge(
            self,
        ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Opsr {
        #[inline(always)]
        fn default() -> Opsr {
            <crate::RegValueT<Opsr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Funrr_SPEC;
    impl crate::sealed::RegSpec for Funrr_SPEC {
        type DataType = u32;
    }

    #[doc = "Functional Retention RAM Configuration Register"]
    pub type Funrr = crate::RegValueT<Funrr_SPEC>;

    impl Funrr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn func_ret_ram_cfg(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Funrr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Funrr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Funrr {
        #[inline(always)]
        fn default() -> Funrr {
            <crate::RegValueT<Funrr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fulrr_SPEC;
    impl crate::sealed::RegSpec for Fulrr_SPEC {
        type DataType = u32;
    }

    #[doc = "Full Retention RAM Configuration Register"]
    pub type Fulrr = crate::RegValueT<Fulrr_SPEC>;

    impl Fulrr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn full_ret_ram_cfg(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Fulrr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Fulrr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Fulrr {
        #[inline(always)]
        fn default() -> Fulrr {
            <crate::RegValueT<Fulrr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Memrr_SPEC;
    impl crate::sealed::RegSpec for Memrr_SPEC {
        type DataType = u32;
    }

    #[doc = "Memory Retention RAM Configuration Register"]
    pub type Memrr = crate::RegValueT<Memrr_SPEC>;

    impl Memrr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn mem_ret_ram_cfg(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Memrr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Memrr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Memrr {
        #[inline(always)]
        fn default() -> Memrr {
            <crate::RegValueT<Memrr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Edtr0_SPEC;
    impl crate::sealed::RegSpec for Edtr0_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Mode Entry Delay Register 0"]
    pub type Edtr0 = crate::RegValueT<Edtr0_SPEC>;

    impl Edtr0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn off_del(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn mem_ret_del(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn logic_ret_del(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn full_ret_del(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Edtr0 {
        #[inline(always)]
        fn default() -> Edtr0 {
            <crate::RegValueT<Edtr0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Edtr1_SPEC;
    impl crate::sealed::RegSpec for Edtr1_SPEC {
        type DataType = u32;
    }

    #[doc = "Power Mode Entry Delay Register 1"]
    pub type Edtr1 = crate::RegValueT<Edtr1_SPEC>;

    impl Edtr1 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn mem_off_del(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Edtr1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Edtr1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn func_ret_del(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Edtr1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Edtr1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Edtr1 {
        #[inline(always)]
        fn default() -> Edtr1 {
            <crate::RegValueT<Edtr1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcdr0_SPEC;
    impl crate::sealed::RegSpec for Dcdr0_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Control Delay Configuration Register 0"]
    pub type Dcdr0 = crate::RegValueT<Dcdr0_SPEC>;

    impl Dcdr0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn clken_rst_dly(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dcdr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Dcdr0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn iso_clken_dly(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Dcdr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Dcdr0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Delay from clock enable assertion to reset de-assertion."]
        #[inline(always)]
        pub fn rst_hwstat_dly(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Dcdr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,Dcdr0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Dcdr0 {
        #[inline(always)]
        fn default() -> Dcdr0 {
            <crate::RegValueT<Dcdr0_SPEC> as RegisterValue<_>>::new(2031616)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcdr1_SPEC;
    impl crate::sealed::RegSpec for Dcdr1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Control Delay Configuration Register 1"]
    pub type Dcdr1 = crate::RegValueT<Dcdr1_SPEC>;

    impl Dcdr1 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn iso_rst_dly(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dcdr1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Dcdr1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn clken_iso_dly(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Dcdr1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Dcdr1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Dcdr1 {
        #[inline(always)]
        fn default() -> Dcdr1 {
            <crate::RegValueT<Dcdr1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Idr0_SPEC;
    impl crate::sealed::RegSpec for Idr0_SPEC {
        type DataType = u32;
    }

    #[doc = "PPU Identification Register 0"]
    pub type Idr0 = crate::RegValueT<Idr0_SPEC>;

    impl Idr0 {
        #[doc = "No. of Device Interface Channels.  The device enumeration is:\nDevice 0: PDCM\nDevice 1: U55\nDevice 2: U55 Sync-Down Bridge"]
        #[inline(always)]
        pub fn devchan(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Idr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Idr0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "No. of operating modes supported is NUM_OPMODE + 1."]
        #[inline(always)]
        pub fn num_opmode(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Idr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Idr0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "OFF support."]
        #[inline(always)]
        pub fn sta_off_spt(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "OFF_EMU support."]
        #[inline(always)]
        pub fn sta_off_emu_spt(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "MEM_RET support."]
        #[inline(always)]
        pub fn sta_mem_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "MEM_RET_EMU support."]
        #[inline(always)]
        pub fn sta_mem_ret_emu_spt(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<11, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "LOGIC_RET support."]
        #[inline(always)]
        pub fn sta_lgc_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<12, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "MEM_OFF support."]
        #[inline(always)]
        pub fn sta_mem_off_spt(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<13, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "FULL_RET support."]
        #[inline(always)]
        pub fn sta_full_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<14, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "FUNC_RET support."]
        #[inline(always)]
        pub fn sta_func_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<15, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "ON support."]
        #[inline(always)]
        pub fn sta_on_spt(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "WARM_RST support.  Ignore this bit.  Do not use WARM_RST."]
        #[inline(always)]
        pub fn sta_wrm_rst_spt(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "DBG_RECOV support."]
        #[inline(always)]
        pub fn sta_dbg_recov_spt(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic OFF support."]
        #[inline(always)]
        pub fn dyn_off_spt(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<20, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic OFF_EMU support."]
        #[inline(always)]
        pub fn dyn_off_emu_spt(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<21, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic MEM_RET support."]
        #[inline(always)]
        pub fn dyn_mem_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<22, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic MEM_RET_EMU support"]
        #[inline(always)]
        pub fn dyn_mem_ret_emu_spt(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<23, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic LOGIC_RET support."]
        #[inline(always)]
        pub fn dyn_lgc_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic MEM_OFF support."]
        #[inline(always)]
        pub fn dyn_mem_off_spt(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<25, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic FULL_RET support."]
        #[inline(always)]
        pub fn dyn_full_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic FUNC_RET support."]
        #[inline(always)]
        pub fn dyn_func_ret_spt(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<27, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic ON support."]
        #[inline(always)]
        pub fn dyn_on_spt(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<28, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Dynamic WARM_RST support."]
        #[inline(always)]
        pub fn dyn_wrm_rst_spt(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, Idr0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<29, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Idr0 {
        #[inline(always)]
        fn default() -> Idr0 {
            <crate::RegValueT<Idr0_SPEC> as RegisterValue<_>>::new(269680899)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Idr1_SPEC;
    impl crate::sealed::RegSpec for Idr1_SPEC {
        type DataType = u32;
    }

    #[doc = "PPU Identification Register 1"]
    pub type Idr1 = crate::RegValueT<Idr1_SPEC>;

    impl Idr1 {
        #[doc = "Power mode entry delay support."]
        #[inline(always)]
        pub fn pwr_mode_entry_del_spt(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Software device delay control configuration support."]
        #[inline(always)]
        pub fn sw_dev_del_spt(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Lock and the lock interrupt event are supported."]
        #[inline(always)]
        pub fn lock_spt(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn mem_ret_ram_reg(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn full_ret_ram_reg(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn func_ret_ram_reg(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Power policy transition completion event status."]
        #[inline(always)]
        pub fn sta_policy_pwr_irq_spt(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Operating policy transition completion event status."]
        #[inline(always)]
        pub fn sta_policy_op_irq_spt(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn op_active(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "OFF to MEM_RET direct transition.  Indicates if direct transitions from OFF to MEM_RET and from OFF_EMU to MEM_RET_EMU are supported."]
        #[inline(always)]
        pub fn off_mem_ret_trans(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Idr1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<12, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Idr1 {
        #[inline(always)]
        fn default() -> Idr1 {
            <crate::RegValueT<Idr1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iidr_SPEC;
    impl crate::sealed::RegSpec for Iidr_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Identification Register"]
    pub type Iidr = crate::RegValueT<Iidr_SPEC>;

    impl Iidr {
        #[doc = "Implementer identification.  \\[11:8\\] The JEP106 continuation code of the implementer.  \\[7\\] Always 0.  \\[6:0\\] The JEP106 identity code of the implementer.  For an Arm implementation, bits \\[11:0\\] are 0x43B."]
        #[inline(always)]
        pub fn implementer(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Iidr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xfff,1,0,u16,u16,Iidr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Minor revision of the product."]
        #[inline(always)]
        pub fn revision(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Iidr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,Iidr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Major revision of the product."]
        #[inline(always)]
        pub fn variant(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Iidr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Iidr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "PPU part identification."]
        #[inline(always)]
        pub fn product_id(
            self,
        ) -> crate::common::RegisterField<20, 0xfff, 1, 0, u16, u16, Iidr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<20,0xfff,1,0,u16,u16,Iidr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Iidr {
        #[inline(always)]
        fn default() -> Iidr {
            <crate::RegValueT<Iidr_SPEC> as RegisterValue<_>>::new(190907451)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Aidr_SPEC;
    impl crate::sealed::RegSpec for Aidr_SPEC {
        type DataType = u32;
    }

    #[doc = "Architecture Identification Register"]
    pub type Aidr = crate::RegValueT<Aidr_SPEC>;

    impl Aidr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn arch_rev_minor(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Aidr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Aidr_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn arch_rev_major(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Aidr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Aidr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Aidr {
        #[inline(always)]
        fn default() -> Aidr {
            <crate::RegValueT<Aidr_SPEC> as RegisterValue<_>>::new(17)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid4_SPEC;
    impl crate::sealed::RegSpec for Pid4_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (PID4)"]
    pub type Pid4 = crate::RegValueT<Pid4_SPEC>;

    impl Pid4 {
        #[doc = "The JEP106 continuation code of the implementer, which is 0x4 hardcoded value."]
        #[inline(always)]
        pub fn implementer_11_8(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pid4_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pid4_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid4 {
        #[inline(always)]
        fn default() -> Pid4 {
            <crate::RegValueT<Pid4_SPEC> as RegisterValue<_>>::new(4)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid0_SPEC;
    impl crate::sealed::RegSpec for Pid0_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (PID0)"]
    pub type Pid0 = crate::RegValueT<Pid0_SPEC>;

    impl Pid0 {
        #[doc = "PPU part identification bits \\[7:0\\]."]
        #[inline(always)]
        pub fn product_id_7_0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Pid0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Pid0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid0 {
        #[inline(always)]
        fn default() -> Pid0 {
            <crate::RegValueT<Pid0_SPEC> as RegisterValue<_>>::new(182)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid1_SPEC;
    impl crate::sealed::RegSpec for Pid1_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (PID1)"]
    pub type Pid1 = crate::RegValueT<Pid1_SPEC>;

    impl Pid1 {
        #[doc = "PPU part identification bits \\[11:8\\]"]
        #[inline(always)]
        pub fn product_id_11_8(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pid1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pid1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "JEP106_ID bits \\[3:0\\]"]
        #[inline(always)]
        pub fn implementer_3_0(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pid1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pid1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid1 {
        #[inline(always)]
        fn default() -> Pid1 {
            <crate::RegValueT<Pid1_SPEC> as RegisterValue<_>>::new(176)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid2_SPEC;
    impl crate::sealed::RegSpec for Pid2_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (PID2)"]
    pub type Pid2 = crate::RegValueT<Pid2_SPEC>;

    impl Pid2 {
        #[doc = "JEDEC JEP106 ID code. See also PID1.JEP_ID\\[3:0\\] and the Standard Manufacturer\'s\nIdentification Code."]
        #[inline(always)]
        pub fn jep106_id_6_4(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Pid2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,Pid2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Indicates the use of a JEDEC-assigned ID value."]
        #[inline(always)]
        pub fn jdec(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pid2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3, 1, 0, Pid2_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Revision identifier for the PCK-600 PPU:\n- 0x0 = r0p0.\n- 0x1 = r0p1, r0p2."]
        #[inline(always)]
        pub fn rev(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pid2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pid2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid2 {
        #[inline(always)]
        fn default() -> Pid2 {
            <crate::RegValueT<Pid2_SPEC> as RegisterValue<_>>::new(27)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid3_SPEC;
    impl crate::sealed::RegSpec for Pid3_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (PID3)"]
    pub type Pid3 = crate::RegValueT<Pid3_SPEC>;

    impl Pid3 {
        #[doc = "Constant LOW (4 bits)"]
        #[inline(always)]
        pub fn pid3_rev_const(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pid3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pid3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Minor revision of the product."]
        #[inline(always)]
        pub fn pid3_revision(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pid3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pid3_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pid3 {
        #[inline(always)]
        fn default() -> Pid3 {
            <crate::RegValueT<Pid3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Id0_SPEC;
    impl crate::sealed::RegSpec for Id0_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (ID0)"]
    pub type Id0 = crate::RegValueT<Id0_SPEC>;

    impl Id0 {
        #[doc = "ID0 hard coded value"]
        #[inline(always)]
        pub fn id0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Id0 {
        #[inline(always)]
        fn default() -> Id0 {
            <crate::RegValueT<Id0_SPEC> as RegisterValue<_>>::new(13)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Id1_SPEC;
    impl crate::sealed::RegSpec for Id1_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (ID1)"]
    pub type Id1 = crate::RegValueT<Id1_SPEC>;

    impl Id1 {
        #[doc = "ID1 hardcoded value"]
        #[inline(always)]
        pub fn id1(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Id1 {
        #[inline(always)]
        fn default() -> Id1 {
            <crate::RegValueT<Id1_SPEC> as RegisterValue<_>>::new(240)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Id2_SPEC;
    impl crate::sealed::RegSpec for Id2_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (ID2)"]
    pub type Id2 = crate::RegValueT<Id2_SPEC>;

    impl Id2 {
        #[doc = "ID2 hardcoded value"]
        #[inline(always)]
        pub fn id2(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Id2 {
        #[inline(always)]
        fn default() -> Id2 {
            <crate::RegValueT<Id2_SPEC> as RegisterValue<_>>::new(5)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Id3_SPEC;
    impl crate::sealed::RegSpec for Id3_SPEC {
        type DataType = u32;
    }

    #[doc = "Implementation Defined Identification Register (ID3)"]
    pub type Id3 = crate::RegValueT<Id3_SPEC>;

    impl Id3 {
        #[doc = "ID3 hardcoded value"]
        #[inline(always)]
        pub fn id3(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id3_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Id3 {
        #[inline(always)]
        fn default() -> Id3 {
            <crate::RegValueT<Id3_SPEC> as RegisterValue<_>>::new(177)
        }
    }
}

#[doc = "Power Domain Controller"]
#[non_exhaustive]
pub struct _Pd;

#[doc = "Power Domain Controller"]
pub type Pd = &'static _Pd;

unsafe impl ::core::marker::Sync for _Pd {}
impl _Pd {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Power Domain Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<pd::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<pd::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Active switch weak enable to active switch strong enable delay"]
    #[inline(always)]
    pub const fn pwr_up_delay(
        &self,
    ) -> &'static crate::common::Reg<pd::PwrUpDelay_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<pd::PwrUpDelay_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _Pd {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod pd {
    #[allow(unused_imports)]
    use crate::common::*;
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
}
