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
#[doc = r"CAN Controller"]
unsafe impl ::core::marker::Send for super::Canfd {}
unsafe impl ::core::marker::Sync for super::Canfd {}
impl super::Canfd {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Global CAN control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }

    #[doc = "Global CAN status register"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "Consolidated interrupt0 cause register"]
    #[inline(always)]
    pub const fn intr0_cause(
        &self,
    ) -> &'static crate::common::Reg<self::Intr0Cause_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Intr0Cause_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4112usize),
            )
        }
    }

    #[doc = "Consolidated interrupt1 cause register"]
    #[inline(always)]
    pub const fn intr1_cause(
        &self,
    ) -> &'static crate::common::Reg<self::Intr1Cause_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Intr1Cause_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4116usize),
            )
        }
    }

    #[doc = "Time Stamp control register"]
    #[inline(always)]
    pub const fn ts_ctl(&self) -> &'static crate::common::Reg<self::TsCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4128usize),
            )
        }
    }

    #[doc = "Time Stamp counter value"]
    #[inline(always)]
    pub const fn ts_cnt(&self) -> &'static crate::common::Reg<self::TsCnt_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsCnt_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4132usize),
            )
        }
    }

    #[doc = "ECC control"]
    #[inline(always)]
    pub const fn ecc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::EccCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4224usize),
            )
        }
    }

    #[doc = "ECC error injection"]
    #[inline(always)]
    pub const fn ecc_err_inj(
        &self,
    ) -> &'static crate::common::Reg<self::EccErrInj_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccErrInj_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4228usize),
            )
        }
    }

    #[doc = "FIFO wrapper around M_TTCAN 3PIP, to enable DMA"]
    #[inline(always)]
    pub fn ch(self) -> &'static crate::common::ClusterRegisterArray<crate::canfd::_Ch, 2, 0x200> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl_SPEC;
impl crate::sealed::RegSpec for Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Global CAN control register"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn stop_req(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "MRAM off\n0= Default MRAM on (with MRAM retained in DeepSleep).\n1= Switch MRAM off (not retained) to save power. Before setting this bit all the CAN channels have to be powered down using the STOP_REQ/ACK bits.\nWhen the MRAM is off any access attempt to it is considered an address error (as if MRAM_SIZE=0).\nAfter switching the MRAM on again software needs to allow for a certain power up time before MRAM can be used, i.e. before STOP_REQ can be de-asserted. The power up time is equivalent to the system SRAM power up time specified in the CPUSS.RAM_PWR_DELAY_CTL register."]
    #[inline(always)]
    pub fn mram_off(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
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
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Global CAN status register"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Clock Stop Acknowledge for each TTCAN IP.\nThese bits are directly driven by m_ttcan_clkstop_ack of each TTCAN IP.\nWhen this bit is set the corresponding TTCAN IP clocks will be gated off, except HCLK will enabled for each AHB write"]
    #[inline(always)]
    pub fn stop_ack(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Status {
    #[inline(always)]
    fn default() -> Status {
        <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intr0Cause_SPEC;
impl crate::sealed::RegSpec for Intr0Cause_SPEC {
    type DataType = u32;
}

#[doc = "Consolidated interrupt0 cause register"]
pub type Intr0Cause = crate::RegValueT<Intr0Cause_SPEC>;

impl Intr0Cause {
    #[doc = "Show pending m_ttcan_int0 of each channel"]
    #[inline(always)]
    pub fn int0(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Intr0Cause_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Intr0Cause_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Intr0Cause {
    #[inline(always)]
    fn default() -> Intr0Cause {
        <crate::RegValueT<Intr0Cause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intr1Cause_SPEC;
impl crate::sealed::RegSpec for Intr1Cause_SPEC {
    type DataType = u32;
}

#[doc = "Consolidated interrupt1 cause register"]
pub type Intr1Cause = crate::RegValueT<Intr1Cause_SPEC>;

impl Intr1Cause {
    #[doc = "Show pending m_ttcan_int1 of each channel"]
    #[inline(always)]
    pub fn int1(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Intr1Cause_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Intr1Cause_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Intr1Cause {
    #[inline(always)]
    fn default() -> Intr1Cause {
        <crate::RegValueT<Intr1Cause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsCtl_SPEC;
impl crate::sealed::RegSpec for TsCtl_SPEC {
    type DataType = u32;
}

#[doc = "Time Stamp control register"]
pub type TsCtl = crate::RegValueT<TsCtl_SPEC>;

impl TsCtl {
    #[doc = "Time Stamp counter prescale value. \nWhen enabled divide the Host clock (HCLK) by PRESCALE+1 to create Time Stamp clock ticks."]
    #[inline(always)]
    pub fn prescale(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TsCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,TsCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Counter enable bit\n0 = Count disabled. Stop counting up and keep the counter value\n1 = Count enabled. Start counting up from the current value"]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TsCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, TsCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TsCtl {
    #[inline(always)]
    fn default() -> TsCtl {
        <crate::RegValueT<TsCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsCnt_SPEC;
impl crate::sealed::RegSpec for TsCnt_SPEC {
    type DataType = u32;
}

#[doc = "Time Stamp counter value"]
pub type TsCnt = crate::RegValueT<TsCnt_SPEC>;

impl TsCnt {
    #[doc = "The counter value of the Time Stamp Counter.\nWhen enabled this counter will count Time Stamp clock ticks from the pre-scaler.\nWhen written this counter and the pre-scaler will reset to 0 (write data is ignored)."]
    #[inline(always)]
    pub fn value(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TsCnt_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,TsCnt_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TsCnt {
    #[inline(always)]
    fn default() -> TsCnt {
        <crate::RegValueT<TsCnt_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccCtl_SPEC;
impl crate::sealed::RegSpec for EccCtl_SPEC {
    type DataType = u32;
}

#[doc = "ECC control"]
pub type EccCtl = crate::RegValueT<EccCtl_SPEC>;

impl EccCtl {
    #[doc = "Enable ECC for CANFD SRAM\nWhen disabled also all error injection functionality is disabled."]
    #[inline(always)]
    pub fn ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for EccCtl {
    #[inline(always)]
    fn default() -> EccCtl {
        <crate::RegValueT<EccCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccErrInj_SPEC;
impl crate::sealed::RegSpec for EccErrInj_SPEC {
    type DataType = u32;
}

#[doc = "ECC error injection"]
pub type EccErrInj = crate::RegValueT<EccErrInj_SPEC>;

impl EccErrInj {
    #[doc = "Specifies the address of the word where an error will be injected on write or an non-correctable error will be suppressed.\nWhen the ERR_EN bit is set an error parity (ERR_PAR) is injected when any write, from bus or a CAN channel, is done to this address.\nWhen the ERR_EN bit is set and the access address matches ERR_ADDR then a non-correctable ECC error or an Address error will NOT result in a bus error or CAN channel shutdown.\nNote that error reporting to the fault structure cannot be suppressed."]
    #[inline(always)]
    pub fn err_addr(
        self,
    ) -> crate::common::RegisterField<2, 0x3fff, 1, 0, u16, u16, EccErrInj_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x3fff,1,0,u16,u16,EccErrInj_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable error injection (ECC_EN must be 1).\nWhen this bit is set the error parity (ERR_PAR) will be used when an AHB write is done to the ERR_ADDR address.\nWhen the error word is read a single or double error will be reported to the fault structure just like for a real ECC error (even if this bit is no longer set).\nWhen this bit is set (and ECC_EN=1) a non-correctable error (ECC or address error) for the ERR_ADDR will not be reported back to the CAN channel or  AHB bus."]
    #[inline(always)]
    pub fn err_en(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, EccErrInj_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,EccErrInj_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECC Parity bits to use for ECC error injection at address ERR_ADDR."]
    #[inline(always)]
    pub fn err_par(
        self,
    ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, EccErrInj_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x7f,1,0,u8,u8,EccErrInj_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccErrInj {
    #[inline(always)]
    fn default() -> EccErrInj {
        <crate::RegValueT<EccErrInj_SPEC> as RegisterValue<_>>::new(65532)
    }
}

#[doc = "FIFO wrapper around M_TTCAN 3PIP, to enable DMA"]
#[non_exhaustive]
pub struct _Ch;

#[doc = "FIFO wrapper around M_TTCAN 3PIP, to enable DMA"]
pub type Ch = &'static _Ch;

unsafe impl ::core::marker::Sync for _Ch {}
impl _Ch {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Receive FIFO Top control"]
    #[inline(always)]
    pub const fn rxftop_ctl(
        &self,
    ) -> &'static crate::common::Reg<ch::RxftopCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::RxftopCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(384usize),
            )
        }
    }

    #[doc = "Receive FIFO 0 Top Status"]
    #[inline(always)]
    pub const fn rxftop0_stat(
        &self,
    ) -> &'static crate::common::Reg<ch::Rxftop0Stat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Rxftop0Stat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(416usize),
            )
        }
    }

    #[doc = "Receive FIFO 0 Top Data"]
    #[inline(always)]
    pub const fn rxftop0_data(
        &self,
    ) -> &'static crate::common::Reg<ch::Rxftop0Data_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Rxftop0Data_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(424usize),
            )
        }
    }

    #[doc = "Receive FIFO 1 Top Status"]
    #[inline(always)]
    pub const fn rxftop1_stat(
        &self,
    ) -> &'static crate::common::Reg<ch::Rxftop1Stat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Rxftop1Stat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(432usize),
            )
        }
    }

    #[doc = "Receive FIFO 1 Top Data"]
    #[inline(always)]
    pub const fn rxftop1_data(
        &self,
    ) -> &'static crate::common::Reg<ch::Rxftop1Data_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Rxftop1Data_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(440usize),
            )
        }
    }

    #[doc = "TTCAN 3PIP, includes FD"]
    #[inline(always)]
    pub const fn m_ttcan(self) -> crate::canfd::ch::MTtcan {
        unsafe { crate::canfd::ch::_MTtcan::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }
}

unsafe impl AsPtr for _Ch {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ch {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxftopCtl_SPEC;
    impl crate::sealed::RegSpec for RxftopCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Receive FIFO Top control"]
    pub type RxftopCtl = crate::RegValueT<RxftopCtl_SPEC>;

    impl RxftopCtl {
        #[doc = "FIFO 0 Top Pointer Enable. \nThis enables the FIFO top pointer logic to set the FIFO Top Address (FnTA) and message word counter.\nThis logic is also disabled when the IP is being reconfigured (CCCR.CCE=1).\nWhen this logic is disabled a Read from RXFTOP0_DATA is undefined."]
        #[inline(always)]
        pub fn f0tpe(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, RxftopCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,RxftopCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FIFO 1 Top Pointer Enable."]
        #[inline(always)]
        pub fn f1tpe(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, RxftopCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,RxftopCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RxftopCtl {
        #[inline(always)]
        fn default() -> RxftopCtl {
            <crate::RegValueT<RxftopCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxftop0Stat_SPEC;
    impl crate::sealed::RegSpec for Rxftop0Stat_SPEC {
        type DataType = u32;
    }

    #[doc = "Receive FIFO 0 Top Status"]
    pub type Rxftop0Stat = crate::RegValueT<Rxftop0Stat_SPEC>;

    impl Rxftop0Stat {
        #[doc = "Current FIFO 0 Top Address.\nThis is a pointer to the next word in the message buffer defined by the FIFO Start Address (FnSA), Get Index (FnGI), the FIFO message size (FnDS) and the message word counter (FnMWC)\nFnTA = FnSA + FnGI * msg_size\\[FnDS\\] + FnMWC"]
        #[inline(always)]
        pub fn f0ta(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Rxftop0Stat_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Rxftop0Stat_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Rxftop0Stat {
        #[inline(always)]
        fn default() -> Rxftop0Stat {
            <crate::RegValueT<Rxftop0Stat_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxftop0Data_SPEC;
    impl crate::sealed::RegSpec for Rxftop0Data_SPEC {
        type DataType = u32;
    }

    #[doc = "Receive FIFO 0 Top Data"]
    pub type Rxftop0Data = crate::RegValueT<Rxftop0Data_SPEC>;

    impl Rxftop0Data {
        #[doc = "When enabled (F0TPE=1) read data from MRAM at location FnTA. This register can have a read side effect if the following conditions are met:\n- M_TTCAN not being reconfigured (CCCR.CCE=0)\n- FIFO Top Pointer logic is enabled (FnTPE=1)\n- FIFO is not empty (FnFL!=0)\nThe read side effect is as follows:\n- if FnMWC pointed to the last word of the message (as indicated by FnDS) then the corresponding message index (FnGI) is automatically acknowledge by a write to FnAI\n- FnMWC is incremented (or restarted if FnMWC pointed to the last word of the message)\n- the FIFO top address FnTA is incremented (with FIFO wrap around) \nWhen this logic is disabled (F0TPE=0) a Read from this register returns undefined data."]
        #[inline(always)]
        pub fn f0td(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Rxftop0Data_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Rxftop0Data_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Rxftop0Data {
        #[inline(always)]
        fn default() -> Rxftop0Data {
            <crate::RegValueT<Rxftop0Data_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxftop1Stat_SPEC;
    impl crate::sealed::RegSpec for Rxftop1Stat_SPEC {
        type DataType = u32;
    }

    #[doc = "Receive FIFO 1 Top Status"]
    pub type Rxftop1Stat = crate::RegValueT<Rxftop1Stat_SPEC>;

    impl Rxftop1Stat {
        #[doc = "See F0TA description"]
        #[inline(always)]
        pub fn f1ta(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Rxftop1Stat_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Rxftop1Stat_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Rxftop1Stat {
        #[inline(always)]
        fn default() -> Rxftop1Stat {
            <crate::RegValueT<Rxftop1Stat_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxftop1Data_SPEC;
    impl crate::sealed::RegSpec for Rxftop1Data_SPEC {
        type DataType = u32;
    }

    #[doc = "Receive FIFO 1 Top Data"]
    pub type Rxftop1Data = crate::RegValueT<Rxftop1Data_SPEC>;

    impl Rxftop1Data {
        #[doc = "See F0TD description"]
        #[inline(always)]
        pub fn f1td(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Rxftop1Data_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Rxftop1Data_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Rxftop1Data {
        #[inline(always)]
        fn default() -> Rxftop1Data {
            <crate::RegValueT<Rxftop1Data_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc = "TTCAN 3PIP, includes FD"]
    #[non_exhaustive]
    pub struct _MTtcan;

    #[doc = "TTCAN 3PIP, includes FD"]
    pub type MTtcan = &'static _MTtcan;

    unsafe impl ::core::marker::Sync for _MTtcan {}
    impl _MTtcan {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Core Release Register"]
        #[inline(always)]
        pub const fn crel(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Crel_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Crel_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Endian Register"]
        #[inline(always)]
        pub const fn endn(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Endn_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Endn_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Data Bit Timing & Prescaler Register"]
        #[inline(always)]
        pub const fn dbtp(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Dbtp_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Dbtp_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "Test Register"]
        #[inline(always)]
        pub const fn test(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Test_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Test_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "RAM Watchdog"]
        #[inline(always)]
        pub const fn rwd(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rwd_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rwd_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "CC Control Register"]
        #[inline(always)]
        pub const fn cccr(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Cccr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Cccr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(24usize),
                )
            }
        }

        #[doc = "Nominal Bit Timing & Prescaler Register"]
        #[inline(always)]
        pub const fn nbtp(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Nbtp_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Nbtp_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(28usize),
                )
            }
        }

        #[doc = "Timestamp Counter Configuration"]
        #[inline(always)]
        pub const fn tscc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tscc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tscc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "Timestamp Counter Value"]
        #[inline(always)]
        pub const fn tscv(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tscv_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tscv_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Timeout Counter Configuration"]
        #[inline(always)]
        pub const fn tocc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tocc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tocc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Timeout Counter Value"]
        #[inline(always)]
        pub const fn tocv(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tocv_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tocv_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(44usize),
                )
            }
        }

        #[doc = "Error Counter Register"]
        #[inline(always)]
        pub const fn ecr(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ecr_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ecr_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
            }
        }

        #[doc = "Protocol Status Register"]
        #[inline(always)]
        pub const fn psr(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Psr_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Psr_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(68usize),
                )
            }
        }

        #[doc = "Transmitter Delay Compensation Register"]
        #[inline(always)]
        pub const fn tdcr(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tdcr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tdcr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(72usize),
                )
            }
        }

        #[doc = "Interrupt Register"]
        #[inline(always)]
        pub const fn ir(&self) -> &'static crate::common::Reg<m_ttcan::Ir_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ir_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(80usize),
                )
            }
        }

        #[doc = "Interrupt Enable"]
        #[inline(always)]
        pub const fn ie(&self) -> &'static crate::common::Reg<m_ttcan::Ie_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ie_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(84usize),
                )
            }
        }

        #[doc = "Interrupt Line Select"]
        #[inline(always)]
        pub const fn ils(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ils_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ils_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(88usize),
                )
            }
        }

        #[doc = "Interrupt Line Enable"]
        #[inline(always)]
        pub const fn ile(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ile_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ile_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(92usize),
                )
            }
        }

        #[doc = "Global Filter Configuration"]
        #[inline(always)]
        pub const fn gfc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Gfc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Gfc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(128usize),
                )
            }
        }

        #[doc = "Standard ID Filter Configuration"]
        #[inline(always)]
        pub const fn sidfc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Sidfc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Sidfc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(132usize),
                )
            }
        }

        #[doc = "Extended ID Filter Configuration"]
        #[inline(always)]
        pub const fn xidfc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Xidfc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Xidfc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(136usize),
                )
            }
        }

        #[doc = "Extended ID AND Mask"]
        #[inline(always)]
        pub const fn xidam(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Xidam_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Xidam_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(144usize),
                )
            }
        }

        #[doc = "High Priority Message Status"]
        #[inline(always)]
        pub const fn hpms(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Hpms_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Hpms_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(148usize),
                )
            }
        }

        #[doc = "New Data 1"]
        #[inline(always)]
        pub const fn ndat1(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ndat1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ndat1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(152usize),
                )
            }
        }

        #[doc = "New Data 2"]
        #[inline(always)]
        pub const fn ndat2(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ndat2_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ndat2_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(156usize),
                )
            }
        }

        #[doc = "Rx FIFO 0 Configuration"]
        #[inline(always)]
        pub const fn rxf0c(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxf0C_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxf0C_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(160usize),
                )
            }
        }

        #[doc = "Rx FIFO 0 Status"]
        #[inline(always)]
        pub const fn rxf0s(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxf0S_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxf0S_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(164usize),
                )
            }
        }

        #[doc = "Rx FIFO 0 Acknowledge"]
        #[inline(always)]
        pub const fn rxf0a(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxf0A_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxf0A_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(168usize),
                )
            }
        }

        #[doc = "Rx Buffer Configuration"]
        #[inline(always)]
        pub const fn rxbc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxbc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxbc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(172usize),
                )
            }
        }

        #[doc = "Rx FIFO 1 Configuration"]
        #[inline(always)]
        pub const fn rxf1c(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxf1C_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxf1C_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(176usize),
                )
            }
        }

        #[doc = "Rx FIFO 1 Status"]
        #[inline(always)]
        pub const fn rxf1s(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxf1S_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxf1S_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(180usize),
                )
            }
        }

        #[doc = "Rx FIFO 1 Acknowledge"]
        #[inline(always)]
        pub const fn rxf1a(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxf1A_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxf1A_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(184usize),
                )
            }
        }

        #[doc = "Rx Buffer / FIFO Element Size Configuration"]
        #[inline(always)]
        pub const fn rxesc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Rxesc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Rxesc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(188usize),
                )
            }
        }

        #[doc = "Tx Buffer Configuration"]
        #[inline(always)]
        pub const fn txbc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(192usize),
                )
            }
        }

        #[doc = "Tx FIFO/Queue Status"]
        #[inline(always)]
        pub const fn txfqs(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txfqs_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txfqs_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(196usize),
                )
            }
        }

        #[doc = "Tx Buffer Element Size Configuration"]
        #[inline(always)]
        pub const fn txesc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txesc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txesc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(200usize),
                )
            }
        }

        #[doc = "Tx Buffer Request Pending"]
        #[inline(always)]
        pub const fn txbrp(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbrp_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbrp_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(204usize),
                )
            }
        }

        #[doc = "Tx Buffer Add Request"]
        #[inline(always)]
        pub const fn txbar(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbar_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbar_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(208usize),
                )
            }
        }

        #[doc = "Tx Buffer Cancellation Request"]
        #[inline(always)]
        pub const fn txbcr(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbcr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbcr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(212usize),
                )
            }
        }

        #[doc = "Tx Buffer Transmission Occurred"]
        #[inline(always)]
        pub const fn txbto(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbto_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbto_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(216usize),
                )
            }
        }

        #[doc = "Tx Buffer Cancellation Finished"]
        #[inline(always)]
        pub const fn txbcf(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbcf_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbcf_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(220usize),
                )
            }
        }

        #[doc = "Tx Buffer Transmission Interrupt Enable"]
        #[inline(always)]
        pub const fn txbtie(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbtie_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbtie_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(224usize),
                )
            }
        }

        #[doc = "Tx Buffer Cancellation Finished Interrupt Enable"]
        #[inline(always)]
        pub const fn txbcie(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txbcie_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txbcie_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(228usize),
                )
            }
        }

        #[doc = "Tx Event FIFO Configuration"]
        #[inline(always)]
        pub const fn txefc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txefc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txefc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(240usize),
                )
            }
        }

        #[doc = "Tx Event FIFO Status"]
        #[inline(always)]
        pub const fn txefs(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txefs_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txefs_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(244usize),
                )
            }
        }

        #[doc = "Tx Event FIFO Acknowledge"]
        #[inline(always)]
        pub const fn txefa(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Txefa_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Txefa_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(248usize),
                )
            }
        }

        #[doc = "TT Trigger Memory Configuration"]
        #[inline(always)]
        pub const fn tttmc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tttmc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tttmc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(256usize),
                )
            }
        }

        #[doc = "TT Reference Message Configuration"]
        #[inline(always)]
        pub const fn ttrmc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttrmc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttrmc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(260usize),
                )
            }
        }

        #[doc = "TT Operation Configuration"]
        #[inline(always)]
        pub const fn ttocf(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttocf_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttocf_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(264usize),
                )
            }
        }

        #[doc = "TT Matrix Limits"]
        #[inline(always)]
        pub const fn ttmlm(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttmlm_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttmlm_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(268usize),
                )
            }
        }

        #[doc = "TUR Configuration"]
        #[inline(always)]
        pub const fn turcf(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Turcf_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Turcf_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(272usize),
                )
            }
        }

        #[doc = "TT Operation Control"]
        #[inline(always)]
        pub const fn ttocn(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttocn_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttocn_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(276usize),
                )
            }
        }

        #[doc = "TT Global Time Preset"]
        #[inline(always)]
        pub const fn ttgtp(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttgtp_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttgtp_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(280usize),
                )
            }
        }

        #[doc = "TT Time Mark"]
        #[inline(always)]
        pub const fn tttmk(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Tttmk_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Tttmk_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(284usize),
                )
            }
        }

        #[doc = "TT Interrupt Register"]
        #[inline(always)]
        pub const fn ttir(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttir_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttir_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(288usize),
                )
            }
        }

        #[doc = "TT Interrupt Enable"]
        #[inline(always)]
        pub const fn ttie(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttie_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttie_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(292usize),
                )
            }
        }

        #[doc = "TT Interrupt Line Select"]
        #[inline(always)]
        pub const fn ttils(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttils_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttils_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(296usize),
                )
            }
        }

        #[doc = "TT Operation Status"]
        #[inline(always)]
        pub const fn ttost(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttost_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttost_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(300usize),
                )
            }
        }

        #[doc = "TUR Numerator Actual"]
        #[inline(always)]
        pub const fn turna(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Turna_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Turna_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(304usize),
                )
            }
        }

        #[doc = "TT Local & Global Time"]
        #[inline(always)]
        pub const fn ttlgt(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttlgt_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttlgt_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(308usize),
                )
            }
        }

        #[doc = "TT Cycle Time & Count"]
        #[inline(always)]
        pub const fn ttctc(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttctc_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttctc_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(312usize),
                )
            }
        }

        #[doc = "TT Capture Time"]
        #[inline(always)]
        pub const fn ttcpt(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttcpt_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttcpt_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(316usize),
                )
            }
        }

        #[doc = "TT Cycle Sync Mark"]
        #[inline(always)]
        pub const fn ttcsm(
            &self,
        ) -> &'static crate::common::Reg<m_ttcan::Ttcsm_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<m_ttcan::Ttcsm_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(320usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _MTtcan {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod m_ttcan {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Crel_SPEC;
        impl crate::sealed::RegSpec for Crel_SPEC {
            type DataType = u32;
        }

        #[doc = "Core Release Register"]
        pub type Crel = crate::RegValueT<Crel_SPEC>;

        impl Crel {
            #[doc = "Time Stamp Day\nTwo digits, BCD-coded. This field is set by generic parameter on M_TTCAN synthesis."]
            #[inline(always)]
            pub fn day(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Crel_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,Crel_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Time Stamp Month\nTwo digits, BCD-coded. This field is set by generic parameter on M_TTCAN synthesis."]
            #[inline(always)]
            pub fn mon(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Crel_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Crel_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Time Stamp Year\nOne digit, BCD-coded. This field is set by generic parameter on M_TTCAN synthesis."]
            #[inline(always)]
            pub fn year(
                self,
            ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Crel_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0xf,1,0,u8,u8,Crel_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Sub-step of Core Release\nOne digit, BCD-coded."]
            #[inline(always)]
            pub fn substep(
                self,
            ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, Crel_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<20,0xf,1,0,u8,u8,Crel_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Step of Core Release\nOne digit, BCD-coded."]
            #[inline(always)]
            pub fn step(
                self,
            ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Crel_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<24,0xf,1,0,u8,u8,Crel_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Core Release\nOne digit, BCD-coded."]
            #[inline(always)]
            pub fn rel(
                self,
            ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Crel_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<28,0xf,1,0,u8,u8,Crel_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Crel {
            #[inline(always)]
            fn default() -> Crel {
                <crate::RegValueT<Crel_SPEC> as RegisterValue<_>>::new(842532361)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Endn_SPEC;
        impl crate::sealed::RegSpec for Endn_SPEC {
            type DataType = u32;
        }

        #[doc = "Endian Register"]
        pub type Endn = crate::RegValueT<Endn_SPEC>;

        impl Endn {
            #[doc = "Endianness Test Value\nThe endianness test value is 0x87654321."]
            #[inline(always)]
            pub fn etv(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Endn_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Endn_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Endn {
            #[inline(always)]
            fn default() -> Endn {
                <crate::RegValueT<Endn_SPEC> as RegisterValue<_>>::new(2271560481)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Dbtp_SPEC;
        impl crate::sealed::RegSpec for Dbtp_SPEC {
            type DataType = u32;
        }

        #[doc = "Data Bit Timing & Prescaler Register"]
        pub type Dbtp = crate::RegValueT<Dbtp_SPEC>;

        impl Dbtp {
            #[doc = "Data (Re)Synchronization Jump Width\n0x0-0xF Valid values are 0 to 15. The actual interpretation by the hardware of this value is\nsuch that one more than the value programmed here is used."]
            #[inline(always)]
            pub fn dsjw(
                self,
            ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Dbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xf,1,0,u8,u8,Dbtp_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Data time segment after sample point\n0x0-0xF Valid values are 0 to 15. The actual interpretation by the hardware of this value is\nsuch that one more than the programmed value is used."]
            #[inline(always)]
            pub fn dtseg2(
                self,
            ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Dbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0xf,1,0,u8,u8,Dbtp_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Data time segment before sample point\n0x00-0x1F Valid values are 0 to 31. The actual interpretation by the hardware of this value is\nsuch that one more than the programmed value is used."]
            #[inline(always)]
            pub fn dtseg1(
                self,
            ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Dbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x1f,1,0,u8,u8,Dbtp_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Data Bit Rate Prescaler\n0x00-0x1F The value by which the oscillator frequency is divided for generating the bit time\nquanta. The bit time is built up from a multiple of this quanta. Valid values for the Bit\nRate Prescaler are 0 to 31. The actual interpretation by the hardware of this value is\nsuch that one more than the value programmed here is used."]
            #[inline(always)]
            pub fn dbrp(
                self,
            ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, Dbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x1f,1,0,u8,u8,Dbtp_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmitter Delay Compensation\n0= Transmitter Delay Compensation disabled\n1= Transmitter Delay Compensation enabled"]
            #[inline(always)]
            pub fn tdc(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, Dbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<23,1,0,Dbtp_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Dbtp {
            #[inline(always)]
            fn default() -> Dbtp {
                <crate::RegValueT<Dbtp_SPEC> as RegisterValue<_>>::new(2611)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Test_SPEC;
        impl crate::sealed::RegSpec for Test_SPEC {
            type DataType = u32;
        }

        #[doc = "Test Register"]
        pub type Test = crate::RegValueT<Test_SPEC>;

        impl Test {
            #[doc = "ASC is not supported by M_TTCAN\nTest ASC Multiplexer Control\nControls output pin m_ttcan_ascm in test mode, ORed with the signal from the FSE\n0= Level at pin m_ttcan_ascm controlled by FSE\n1= Level at pin m_ttcan_ascm = \'1\'"]
            #[inline(always)]
            pub fn tam(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Test_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Test_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "ASC is not supported by M_TTCAN\nTest ASC Transmit Control\nControls output pin m_ttcan_asct in test mode, ORed with the signal from the FSE\n0= Level at pin m_ttcan_asct controlled by FSE\n1= Level at pin m_ttcan_asct = \'1\'"]
            #[inline(always)]
            pub fn tat(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Test_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Test_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "ASC is not supported by M_TTCAN\nCheck ASC Multiplexer Control\nMonitors level at output pin m_ttcan_ascm.\n0= Output pin m_ttcan_ascm = \'0\'\n1= Output pin m_ttcan_ascm = \'1\'"]
            #[inline(always)]
            pub fn cam(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Test_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Test_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "ASC is not supported by M_TTCAN\nCheck ASC Transmit Control\nMonitors level at output pin m_ttcan_asct.\n0= Output pin m_ttcan_asct = \'0\'"]
            #[inline(always)]
            pub fn cat(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Test_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Test_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Loop Back Mode\n0= Reset value, Loop Back Mode is disabled\n1= Loop Back Mode is enabled (see Section 3.1.9, Test Modes)"]
            #[inline(always)]
            pub fn lbck(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Test_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Test_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Control of Transmit Pin\n00 Reset value, m_ttcan_tx controlled by the CAN Core, updated at the end of the CAN bit time\n01 Sample Point can be monitored at pin m_ttcan_tx\n10 Dominant (\'0\') level at pin m_ttcan_tx\n11 Recessive (\'1\') at pin m_ttcan_tx"]
            #[inline(always)]
            pub fn tx(
                self,
            ) -> crate::common::RegisterField<5, 0x3, 1, 0, u8, u8, Test_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<5,0x3,1,0,u8,u8,Test_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Receive Pin\nMonitors the actual value of pin m_ttcan_rx\n0= The CAN bus is dominant (m_ttcan_rx = \'0\')\n1= The CAN bus is recessive (m_ttcan_rx = \'1\')"]
            #[inline(always)]
            pub fn rx(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Test_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,Test_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Test {
            #[inline(always)]
            fn default() -> Test {
                <crate::RegValueT<Test_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rwd_SPEC;
        impl crate::sealed::RegSpec for Rwd_SPEC {
            type DataType = u32;
        }

        #[doc = "RAM Watchdog"]
        pub type Rwd = crate::RegValueT<Rwd_SPEC>;

        impl Rwd {
            #[doc = "Watchdog Configuration\nStart value of the Message RAM Watchdog Counter. With the reset value of \'00\' the counter is\ndisabled."]
            #[inline(always)]
            pub fn wdc(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Rwd_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,Rwd_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Watchdog Value\nActual Message RAM Watchdog Counter Value."]
            #[inline(always)]
            pub fn wdv(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Rwd_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Rwd_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rwd {
            #[inline(always)]
            fn default() -> Rwd {
                <crate::RegValueT<Rwd_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Cccr_SPEC;
        impl crate::sealed::RegSpec for Cccr_SPEC {
            type DataType = u32;
        }

        #[doc = "CC Control Register"]
        pub type Cccr = crate::RegValueT<Cccr_SPEC>;

        impl Cccr {
            #[doc = "Initialization\n0= Normal Operation\n1= Initialization is started"]
            #[inline(always)]
            pub fn init(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Configuration Change Enable\n0= The CPU has no write access to the protected configuration registers\n1= The CPU has write access to the protected configuration registers (while CCCR.INIT = \'1\')"]
            #[inline(always)]
            pub fn cce(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Restricted Operation Mode\nBit ASM can only be set by the Host when both CCE and INIT are set to \'1\'. The bit can be reset by\nthe Host at any time. For a description of the Restricted Operation Mode see Section 3.1.5.\n0= Normal CAN operation\n1= Restricted Operation Mode active"]
            #[inline(always)]
            pub fn asm(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Clock Stop Acknowledge\n0= No clock stop acknowledged\n1= M_TTCAN may be set in power down by stopping m_ttcan_hclk and m_ttcan_cclk"]
            #[inline(always)]
            pub fn csa(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Clock Stop Request, not supported by M_TTCAN use CTL.STOP_REQ at the group level instead.\n0= No clock stop is requested\n1= Clock stop requested. When clock stop is requested, first INIT and then CSA will be set after\nall pending transfer requests have been completed and the CAN bus reached idle."]
            #[inline(always)]
            pub fn csr(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bus Monitoring Mode\nBit MON can only be set by the Host when both CCE and INIT are set to \'1\'. The bit can be reset by\nthe Host at any time.\n0= Bus Monitoring Mode is disabled\n1= Bus Monitoring Mode is enabled"]
            #[inline(always)]
            pub fn mon_(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Disable Automatic Retransmission\n0= Automatic retransmission of messages not transmitted successfully enabled\n1= Automatic retransmission disabled"]
            #[inline(always)]
            pub fn dar(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Test Mode Enable\n0= Normal operation, register TEST holds reset values\n1= Test Mode, write access to register TEST enabled"]
            #[inline(always)]
            pub fn test(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "FD Operation Enable\n0= FD operation disabled\n1= FD operation enabled"]
            #[inline(always)]
            pub fn fdoe(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Rate Switch Enable\n0= Bit rate switching for transmissions disabled\n1= Bit rate switching for transmissions enabled"]
            #[inline(always)]
            pub fn brse(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Protocol Exception Handling Disable\n0= Protocol exception handling enabled\n1= Protocol exception handling disabled"]
            #[inline(always)]
            pub fn pxhd(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Edge Filtering during Bus Integration\n0= Edge filtering disabled\n1= Two consecutive dominant tq required to detect an edge for hard synchronization"]
            #[inline(always)]
            pub fn efbi(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmit Pause\nIf this bit is set, the M_TTCAN pauses for two CAN bit times before starting the next transmission\nafter itself has successfully transmitted a frame (see Section 3.5).\n0= Transmit pause disabled\n1= Transmit pause enabled"]
            #[inline(always)]
            pub fn txp(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Non ISO Operation\nIf this bit is set, the M_TTCAN uses the CAN FD frame format as specified by the Bosch CAN FD\nSpecification V1.0.\n0= CAN FD frame format according to ISO 11898-1:2015\n1= CAN FD frame format according to Bosch CAN FD Specification V1.0 addressing the non-ISO CAN FD"]
            #[inline(always)]
            pub fn niso(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Cccr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Cccr_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Cccr {
            #[inline(always)]
            fn default() -> Cccr {
                <crate::RegValueT<Cccr_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Nbtp_SPEC;
        impl crate::sealed::RegSpec for Nbtp_SPEC {
            type DataType = u32;
        }

        #[doc = "Nominal Bit Timing & Prescaler Register"]
        pub type Nbtp = crate::RegValueT<Nbtp_SPEC>;

        impl Nbtp {
            #[doc = "Nominal Time segment after sample point\n0x01-0x7F Valid values are 1 to 127. The actual interpretation by the hardware of this value is\nsuch that one more than the programmed value is used."]
            #[inline(always)]
            pub fn ntseg2(
                self,
            ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Nbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Nbtp_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Nominal Time segment before sample point\n0x01-0xFF Valid values are 1 to 255. The actual interpretation by the hardware of this value is\nsuch that one more than the programmed value is used."]
            #[inline(always)]
            pub fn ntseg1(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Nbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Nbtp_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Nominal Bit Rate Prescaler\n0x000-0x1FFThe value by which the oscillator frequency is divided for generating the bit time\nquanta. The bit time is built up from a multiple of this quanta. Valid values for the Bit\nRate Prescaler are 0 to 511. The actual interpretation by the hardware of this value is\nsuch that one more than the value programmed here is used."]
            #[inline(always)]
            pub fn nbrp(
                self,
            ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, Nbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    16,
                    0x1ff,
                    1,
                    0,
                    u16,
                    u16,
                    Nbtp_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Nominal (Re)Synchronization Jump Width\n0x00-0x7F Valid values are 0 to 127. The actual interpretation by the hardware of this value is\nsuch that one more than the value programmed here is used."]
            #[inline(always)]
            pub fn nsjw(
                self,
            ) -> crate::common::RegisterField<25, 0x7f, 1, 0, u8, u8, Nbtp_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<25,0x7f,1,0,u8,u8,Nbtp_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Nbtp {
            #[inline(always)]
            fn default() -> Nbtp {
                <crate::RegValueT<Nbtp_SPEC> as RegisterValue<_>>::new(100665859)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tscc_SPEC;
        impl crate::sealed::RegSpec for Tscc_SPEC {
            type DataType = u32;
        }

        #[doc = "Timestamp Counter Configuration"]
        pub type Tscc = crate::RegValueT<Tscc_SPEC>;

        impl Tscc {
            #[doc = "Timestamp Select, should always be set to external timestamp counter\n00= Timestamp counter value always 0x0000\n01= Timestamp counter value incremented according to TCP\n10= External timestamp counter value used\n11= Same as \'00\'"]
            #[inline(always)]
            pub fn tss(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Tscc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,Tscc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timestamp Counter Prescaler (still used for TOCC)\n0x0-0xF Configures the timestamp and timeout counters time unit in multiples of CAN bit times\n\\[1...16\\]. The actual interpretation by the hardware of this value is such that one more\nthan the value programmed here is used."]
            #[inline(always)]
            pub fn tcp(
                self,
            ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Tscc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xf,1,0,u8,u8,Tscc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Tscc {
            #[inline(always)]
            fn default() -> Tscc {
                <crate::RegValueT<Tscc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tscv_SPEC;
        impl crate::sealed::RegSpec for Tscv_SPEC {
            type DataType = u32;
        }

        #[doc = "Timestamp Counter Value"]
        pub type Tscv = crate::RegValueT<Tscv_SPEC>;

        impl Tscv {
            #[doc = "Timestamp Counter, not used for M_TTCAN\nThe internal/external Timestamp Counter value is captured on start of frame (both Rx and Tx).\nWhen TSCC.TSS = \'01\', the Timestamp Counter is incremented in multiples of CAN bit times\n\\[1...16\\] depending on the configuration of TSCC.TCP. A wrap around sets interrupt flag IR.TSW.\nWrite access resets the counter to zero. When TSCC.TSS = \'10\', TSC reflects the external\nTimestamp Counter value. A write access has no impact."]
            #[inline(always)]
            pub fn tsc(
                self,
            ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Tscv_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Tscv_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Tscv {
            #[inline(always)]
            fn default() -> Tscv {
                <crate::RegValueT<Tscv_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tocc_SPEC;
        impl crate::sealed::RegSpec for Tocc_SPEC {
            type DataType = u32;
        }

        #[doc = "Timeout Counter Configuration"]
        pub type Tocc = crate::RegValueT<Tocc_SPEC>;

        impl Tocc {
            #[doc = "Enable Timeout Counter\n0= Timeout Counter disabled\n1= Timeout Counter enabled"]
            #[inline(always)]
            pub fn etoc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Tocc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Tocc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timeout Select\nWhen operating in Continuous mode, a write to TOCV presets the counter to the value configured\nby TOCC.TOP and continues down-counting. When the Timeout Counter is controlled by one of the\nFIFOs, an empty FIFO presets the counter to the value configured by TOCC.TOP. Down-counting\nis started when the first FIFO element is stored.\n00= Continuous operation\n01= Timeout controlled by Tx Event FIFO\n10= Timeout controlled by Rx FIFO 0\n11= Timeout controlled by Rx FIFO 1"]
            #[inline(always)]
            pub fn tos(
                self,
            ) -> crate::common::RegisterField<1, 0x3, 1, 0, u8, u8, Tocc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<1,0x3,1,0,u8,u8,Tocc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timeout Period\nStart value of the Timeout Counter (down-counter). Configures the Timeout Period."]
            #[inline(always)]
            pub fn top(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Tocc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Tocc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Tocc {
            #[inline(always)]
            fn default() -> Tocc {
                <crate::RegValueT<Tocc_SPEC> as RegisterValue<_>>::new(4294901760)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tocv_SPEC;
        impl crate::sealed::RegSpec for Tocv_SPEC {
            type DataType = u32;
        }

        #[doc = "Timeout Counter Value"]
        pub type Tocv = crate::RegValueT<Tocv_SPEC>;

        impl Tocv {
            #[doc = "Timeout Counter\nThe Timeout Counter is decremented in multiples of CAN bit times \\[1...16\\] depending on the\nconfiguration of TSCC.TCP. When decremented to zero, interrupt flag IR.TOO is set and the\nTimeout Counter is stopped. Start and reset/restart conditions are configured via TOCC.TOS."]
            #[inline(always)]
            pub fn toc(
                self,
            ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Tocv_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Tocv_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Tocv {
            #[inline(always)]
            fn default() -> Tocv {
                <crate::RegValueT<Tocv_SPEC> as RegisterValue<_>>::new(65535)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ecr_SPEC;
        impl crate::sealed::RegSpec for Ecr_SPEC {
            type DataType = u32;
        }

        #[doc = "Error Counter Register"]
        pub type Ecr = crate::RegValueT<Ecr_SPEC>;

        impl Ecr {
            #[doc = "Transmit Error Counter\nActual state of the Transmit Error Counter, values between 0 and 255"]
            #[inline(always)]
            pub fn tec(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Ecr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,Ecr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Receive Error Counter\nActual state of the Receive Error Counter, values between 0 and 127"]
            #[inline(always)]
            pub fn rec(
                self,
            ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Ecr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Ecr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Receive Error Passive\n0= The Receive Error Counter is below the error passive level of 128\n1= The Receive Error Counter has reached the error passive level of 128"]
            #[inline(always)]
            pub fn rp(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ecr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ecr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "CAN Error Logging\nThe counter is incremented each time when a CAN protocol error causes the Transmit Error Counter\nor the Receive Error Counter to be incremented. It is reset by read access to CEL. The counter stops\nat 0xFF; the next increment of TEC or REC sets interrupt flag IR.ELO."]
            #[inline(always)]
            pub fn cel(
                self,
            ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Ecr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0xff,1,0,u8,u8,Ecr_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ecr {
            #[inline(always)]
            fn default() -> Ecr {
                <crate::RegValueT<Ecr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Psr_SPEC;
        impl crate::sealed::RegSpec for Psr_SPEC {
            type DataType = u32;
        }

        #[doc = "Protocol Status Register"]
        pub type Psr = crate::RegValueT<Psr_SPEC>;

        impl Psr {
            #[doc = "Last Error Code,\nSet on Read0\nThe LEC indicates the type of the last error to occur on the CAN bus. This field will be cleared to \'0\'\nwhen a message has been transferred (reception or transmission) without error.\n\n0= No Error: No error occurred since LEC has been reset by successful reception or transmission.\n1= Stuff Error: More than 5 equal bits in a sequence have occurred in a part of a received message where this is not allowed.\n2= Form Error: A fixed format part of a received frame has the wrong format.\n3= AckError: The message transmitted by the M_TTCAN was not acknowledged by another node.\n4= Bit1Error: During the transmission of a message (with the exception of the arbitration field),\nthe device wanted to send a recessive level (bit of logical value \'1\'), but the monitored bus\n value was dominant. \n5= Bit0Error: During the transmission of a message (or acknowledge bit, or active error flag, or\noverload flag), the device wanted to send a dominant level (data or identifier bit logical value\n0\'), but the monitored bus value was recessive. During Bus_Off recovery this status is set\neach time a sequence of 11 recessive bits has been monitored. This enables the CPU to\nmonitor the proceeding of the Bus_Off recovery sequence (indicating the bus is not stuck at\ndominant or continuously disturbed).\n6= CRCError: The CRC check sum of a received message was incorrect. The CRC of an incoming\nmessage does not match with the CRC calculated from the received data.\n7= NoChange: Any read access to the Protocol Status Register re-initializes the LEC to \'7\'.\nWhen the LEC shows the value \'7\', no CAN bus event was detected since the last CPU read\naccess to the Protocol Status Register."]
            #[inline(always)]
            pub fn lec(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Activity\nMonitors the module\'s CAN communication state.\n00= Synchronizing - node is synchronizing on CAN communication\n01= Idle - node is neither receiver nor transmitter\n10= Receiver - node is operating as receiver\n11= Transmitter - node is operating as transmitter"]
            #[inline(always)]
            pub fn act(
                self,
            ) -> crate::common::RegisterField<3, 0x3, 1, 0, u8, u8, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<3,0x3,1,0,u8,u8,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Error Passive\n0= The M_CAN is in the Error_Active state. It normally takes part in bus communication and sends an active error flag when an error has been detected\n1= The M_CAN is in the Error_Passive state"]
            #[inline(always)]
            pub fn ep(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Psr_SPEC, crate::common::R> {
                crate::common::RegisterFieldBool::<5,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Warning Status\n0= Both error counters are below the Error_Warning limit of 96\n1= At least one of error counter has reached the Error_Warning limit of 96"]
            #[inline(always)]
            pub fn ew(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Psr_SPEC, crate::common::R> {
                crate::common::RegisterFieldBool::<6,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Bus_Off Status\n0= The M_CAN is not Bus_Off\n1= The M_CAN is in Bus_Off state"]
            #[inline(always)]
            pub fn bo(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Psr_SPEC, crate::common::R> {
                crate::common::RegisterFieldBool::<7,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Data Phase Last Error Code\n, Set on Read\nType of last error that occurred in the data phase of a CAN FD format frame with its BRS flag set. Coding is the same as for LEC. This field will be cleared to zero when a CAN FD format frame with its BRS flag set has been transferred (reception or transmission) without error."]
            #[inline(always)]
            pub fn dlec(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "ESI flag of last received CAN FD Message\n, Reset on Read\nThis bit is set together with RFDF, independent of acceptance filtering.\n0= Last received CAN FD message did not have its ESI flag set\n1= Last received CAN FD message had its ESI flag set"]
            #[inline(always)]
            pub fn resi(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "BRS flag of last received CAN FD Message\n, Reset on Read\nThis bit is set together with RFDF, independent of acceptance filtering.\n0= Last received CAN FD message did not have its BRS flag set\n1= Last received CAN FD message had its BRS flag set"]
            #[inline(always)]
            pub fn rbrs(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Received a CAN FD Message\n, Reset on Read\nThis bit is set independent of acceptance filtering.\n0= Since this bit was reset by the CPU, no CAN FD message has been received\n1= Message in CAN FD format with FDF flag set has been received"]
            #[inline(always)]
            pub fn rfdf(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Protocol Exception Event\n, Reset on Read\n0= No protocol exception event occurred since last read access\n1= Protocol exception event occurred"]
            #[inline(always)]
            pub fn pxe(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,Psr_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Transmitter Delay Compensation Value\n0x00-0x7F Position of the secondary sample point, defined by the sum of the measured delay from m_can_tx to m_can_rx and TDCR.TDCO. The SSP position is, in the data phase, the number of mtq between the start of the transmitted bit and the secondary sample point. Valid values are 0 to 127 mtq."]
            #[inline(always)]
            pub fn tdcv(
                self,
            ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Psr_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Psr_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Psr {
            #[inline(always)]
            fn default() -> Psr {
                <crate::RegValueT<Psr_SPEC> as RegisterValue<_>>::new(1799)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tdcr_SPEC;
        impl crate::sealed::RegSpec for Tdcr_SPEC {
            type DataType = u32;
        }

        #[doc = "Transmitter Delay Compensation Register"]
        pub type Tdcr = crate::RegValueT<Tdcr_SPEC>;

        impl Tdcr {
            #[doc = "Transmitter Delay Compensation Filter Window Length\n0x00-0x7F Defines the minimum value for the SSP position, dominant edges on m_ttcan_rx\nthat would result in an earlier SSP position are ignored for transmitter delay measurement.\nThe feature is enabled when TDCF is configured to a value greater than\nTDCO. Valid values are 0 to 127 mtq"]
            #[inline(always)]
            pub fn tdcf(
                self,
            ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Tdcr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Tdcr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmitter Delay Compensation Offset\n0x00-0x7F Offset value defining the distance between the measured delay from m_ttcan_tx to\nm_ttcan_rx and the secondary sample point. Valid values are 0 to 127 mtq."]
            #[inline(always)]
            pub fn tdco(
                self,
            ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Tdcr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Tdcr_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Tdcr {
            #[inline(always)]
            fn default() -> Tdcr {
                <crate::RegValueT<Tdcr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ir_SPEC;
        impl crate::sealed::RegSpec for Ir_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt Register"]
        pub type Ir = crate::RegValueT<Ir_SPEC>;

        impl Ir {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf0n(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<0,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf0w(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<1,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf0f(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<2,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf0l_(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<3,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf1n(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<4,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf1w(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<5,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf1f(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<6,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rf1l_(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<7,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn hpm(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<8,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tc(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ir_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<9,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tcf(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tfe(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tefn(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tefw(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn teff(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tefl_(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn tsw(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mraf(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn too(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn drx(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Error Corrected\nThis bit always reads as 0."]
            #[inline(always)]
            pub fn bec(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Error Uncorrected\nMessage RAM bit error detected, uncorrected. The flag is set in the folloiwng cases.\n- M_TTCAN detects uncorrectable ECC error from Message RAM when ECC is enabled and ECC error injection is disabled.\n- M_TTCAN reads from an out of range Message RAM address.\nMessage RAM bit error sets CCCR.INIT to \'1\'. This is done to avoid transmission of corrupted data.\n0= No bit error detected when reading from Message RAM\n1= Bit error detected, uncorrected"]
            #[inline(always)]
            pub fn beu(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<21,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn elo(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<22,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn ep_(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<23,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn ew_(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn bo_(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn wdi(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn pea(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn ped(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn ara(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Ir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<29,1,0,Ir_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ir {
            #[inline(always)]
            fn default() -> Ir {
                <crate::RegValueT<Ir_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ie_SPEC;
        impl crate::sealed::RegSpec for Ie_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt Enable"]
        pub type Ie = crate::RegValueT<Ie_SPEC>;

        impl Ie {
            #[doc = "Rx FIFO 0 New Message Interrupt Enable\n \n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf0ne(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<0,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Watermark Reached Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf0we(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<1,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Full Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf0fe(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<2,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Message Lost Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf0le(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<3,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 New Message Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf1ne(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<4,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Watermark Reached Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf1we(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<5,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Full Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf1fe(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<6,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Message Lost Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rf1le(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<7,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "High Priority Message Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn hpme(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<8,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmission Completed Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tce(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ie_SPEC, crate::common::RW> {
                crate::common::RegisterFieldBool::<9,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmission Cancellation Finished Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tcfe(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx FIFO Empty Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt EnabledTx FIFO Empty Interrupt Enable"]
            #[inline(always)]
            pub fn tfee(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIDO New Entry Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tefne(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Watermark Reached Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tefwe(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Full Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn teffe(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Event Lost Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tefle(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timestamp Wraparound Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tswe(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Message RAM Access Failure Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn mrafe(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timeout Occurred Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn tooe(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Message stored to Dedicated Rx Buffer Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn drxe(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Error Corrected Interrupt Enable (not used in M_TTCAN)\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn bece(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Error Uncorrected Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn beue(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<21,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Error Logging Overflow Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn eloe(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<22,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Error Passive Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn epe(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<23,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Warning Status Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn ewe(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bus_Off Status Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn boe(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Watchdog Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn wdie(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Protocol Error in Arbitration Phase Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn peae(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Protocol Error in Data Phase Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn pede(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn arae(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Ie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<29,1,0,Ie_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ie {
            #[inline(always)]
            fn default() -> Ie {
                <crate::RegValueT<Ie_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ils_SPEC;
        impl crate::sealed::RegSpec for Ils_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt Line Select"]
        pub type Ils = crate::RegValueT<Ils_SPEC>;

        impl Ils {
            #[doc = "Rx FIFO 0 New Message Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf0nl(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Watermark Reached Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf0wl(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Full Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf0fl(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Message Lost Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf0ll(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 New Message Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf1nl(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Watermark Reached Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf1wl(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Full Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf1fl(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Message Lost Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rf1ll(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "High Priority Message Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn hpml(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmission Completed Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tcl(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmission Cancellation Finished Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tcfl(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx FIFO Empty Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tfel(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO New Entry Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tefnl(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Watermark Reached Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tefwl(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Full Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn teffl(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Event Lost Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tefll(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timestamp Wraparound Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tswl(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Message RAM Access Failure Interrupt Select  \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn mrafl(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Timeout Occurred Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn tool(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Message stored to Dedicated Rx Buffer Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn drxl(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Error Corrected Interrupt Select  (not used in M_TTCAN) \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn becl(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bit Error Uncorrected Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn beul(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<21,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Error Logging Overflow Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn elol(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<22,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Error Passive Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn epl(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<23,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Warning Status Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn ewl(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Bus_Off Status Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn bol(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Watchdog Interrupt Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn wdil(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Protocol Error in Arbitration Phase Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn peal(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Protocol Error in Data Phase Select \n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn pedl(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn aral(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Ils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<29,1,0,Ils_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ils {
            #[inline(always)]
            fn default() -> Ils {
                <crate::RegValueT<Ils_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ile_SPEC;
        impl crate::sealed::RegSpec for Ile_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt Line Enable"]
        pub type Ile = crate::RegValueT<Ile_SPEC>;

        impl Ile {
            #[doc = "Enable Interrupt Line 0\n0= Interrupt line m_ttcan_int0 disabled\n1= Interrupt line m_ttcan_int0 enabled"]
            #[inline(always)]
            pub fn eint0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ile_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ile_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable Interrupt Line 1\n0= Interrupt line m_ttcan_int1 disabled\n1= Interrupt line m_ttcan_int1 enabled"]
            #[inline(always)]
            pub fn eint1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ile_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ile_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ile {
            #[inline(always)]
            fn default() -> Ile {
                <crate::RegValueT<Ile_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Gfc_SPEC;
        impl crate::sealed::RegSpec for Gfc_SPEC {
            type DataType = u32;
        }

        #[doc = "Global Filter Configuration"]
        pub type Gfc = crate::RegValueT<Gfc_SPEC>;

        impl Gfc {
            #[doc = "Reject Remote Frames Extended\n0= Filter remote frames with 29-bit extended IDs\n1= Reject all remote frames with 29-bit extended IDs"]
            #[inline(always)]
            pub fn rrfe(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Gfc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Gfc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Reject Remote Frames Standard\n0= Filter remote frames with 11-bit standard IDs\n1= Reject all remote frames with 11-bit standard IDs"]
            #[inline(always)]
            pub fn rrfs(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Gfc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Gfc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Accept Non-matching Frames Extended\nDefines how received messages with 29-bit IDs that do not match any element of the filter list are\ntreated.\n00= Accept in Rx FIFO 0\n01= Accept in Rx FIFO 1\n10= Reject\n11= Reject"]
            #[inline(always)]
            pub fn anfe(
                self,
            ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Gfc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<2,0x3,1,0,u8,u8,Gfc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Accept Non-matching Frames Standard\nDefines how received messages with 11-bit IDs that do not match any element of the filter list are\ntreated.\n00= Accept in Rx FIFO 0\n01= Accept in Rx FIFO 1\n10= Reject\n11= Reject"]
            #[inline(always)]
            pub fn anfs(
                self,
            ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Gfc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0x3,1,0,u8,u8,Gfc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Gfc {
            #[inline(always)]
            fn default() -> Gfc {
                <crate::RegValueT<Gfc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Sidfc_SPEC;
        impl crate::sealed::RegSpec for Sidfc_SPEC {
            type DataType = u32;
        }

        #[doc = "Standard ID Filter Configuration"]
        pub type Sidfc = crate::RegValueT<Sidfc_SPEC>;

        impl Sidfc {
            #[doc = "Filter List Standard Start Address\nStart address of standard Message ID filter list (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn flssa(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Sidfc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Sidfc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "List Size Standard\n0= No standard Message ID filter\n1-128= Number of standard Message ID filter elements\n128= Values greater than 128 are interpreted as 128"]
            #[inline(always)]
            pub fn lss(
                self,
            ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Sidfc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xff,1,0,u8,u8,Sidfc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Sidfc {
            #[inline(always)]
            fn default() -> Sidfc {
                <crate::RegValueT<Sidfc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Xidfc_SPEC;
        impl crate::sealed::RegSpec for Xidfc_SPEC {
            type DataType = u32;
        }

        #[doc = "Extended ID Filter Configuration"]
        pub type Xidfc = crate::RegValueT<Xidfc_SPEC>;

        impl Xidfc {
            #[doc = "Filter List Extended Start Address\nStart address of extended Message ID filter list (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn flesa(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Xidfc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Xidfc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "List Size Extended\n0= No extended Message ID filter\n1-64= Number of extended Message ID filter elements\n64= Values greater than 64 are interpreted as 64"]
            #[inline(always)]
            pub fn lse(
                self,
            ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Xidfc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Xidfc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Xidfc {
            #[inline(always)]
            fn default() -> Xidfc {
                <crate::RegValueT<Xidfc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Xidam_SPEC;
        impl crate::sealed::RegSpec for Xidam_SPEC {
            type DataType = u32;
        }

        #[doc = "Extended ID AND Mask"]
        pub type Xidam = crate::RegValueT<Xidam_SPEC>;

        impl Xidam {
            #[doc = "Extended ID Mask\nFor acceptance filtering of extended frames the Extended ID AND Mask is ANDed with the Message\nID of a received frame. Intended for masking of 29-bit IDs in SAE J1939. With the reset value of all\nbits set to one the mask is not active."]
            #[inline(always)]
            pub fn eidm(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                Xidam_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Xidam_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Xidam {
            #[inline(always)]
            fn default() -> Xidam {
                <crate::RegValueT<Xidam_SPEC> as RegisterValue<_>>::new(536870911)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Hpms_SPEC;
        impl crate::sealed::RegSpec for Hpms_SPEC {
            type DataType = u32;
        }

        #[doc = "High Priority Message Status"]
        pub type Hpms = crate::RegValueT<Hpms_SPEC>;

        impl Hpms {
            #[doc = "Buffer Index\nIndex of Rx FIFO element to which the message was stored. Only valid when MSI\\[1\\] = \'1\'."]
            #[inline(always)]
            pub fn bidx(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Hpms_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Hpms_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Message Storage Indicator\n00= No FIFO selected\n01= FIFO message lost\n10= Message stored in FIFO 0\n11= Message stored in FIFO 1"]
            #[inline(always)]
            pub fn msi(
                self,
            ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Hpms_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<6,0x3,1,0,u8,u8,Hpms_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Filter Index\nIndex of matching filter element. Range is 0 to SIDFC.LSS - 1 resp. XIDFC.LSE - 1."]
            #[inline(always)]
            pub fn fidx(
                self,
            ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Hpms_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Hpms_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Filter List\nIndicates the filter list of the matching filter element.\n0= Standard Filter List\n1= Extended Filter List"]
            #[inline(always)]
            pub fn flst(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Hpms_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,Hpms_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Hpms {
            #[inline(always)]
            fn default() -> Hpms {
                <crate::RegValueT<Hpms_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ndat1_SPEC;
        impl crate::sealed::RegSpec for Ndat1_SPEC {
            type DataType = u32;
        }

        #[doc = "New Data 1"]
        pub type Ndat1 = crate::RegValueT<Ndat1_SPEC>;

        impl Ndat1 {
            #[doc = "New Data\nThe register holds the New Data flags of Rx Buffers 0 to 31. The flags are set when the respective\nRx Buffer has been updated from a received frame. The flags remain set until the Host clears them.\nA flag is cleared by writing a \'1\' to the corresponding bit position. Writing a \'0\' has no effect. A hard\nreset will clear the register.\n0= Rx Buffer not updated\n1= Rx Buffer updated from new message"]
            #[inline(always)]
            pub fn nd(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Ndat1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Ndat1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ndat1 {
            #[inline(always)]
            fn default() -> Ndat1 {
                <crate::RegValueT<Ndat1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ndat2_SPEC;
        impl crate::sealed::RegSpec for Ndat2_SPEC {
            type DataType = u32;
        }

        #[doc = "New Data 2"]
        pub type Ndat2 = crate::RegValueT<Ndat2_SPEC>;

        impl Ndat2 {
            #[doc = "New Data\nThe register holds the New Data flags of Rx Buffers 32 to 63. The flags are set when the respective\nRx Buffer has been updated from a received frame. The flags remain set until the Host clears them.\nA flag is cleared by writing a \'1\' to the corresponding bit position. Writing a \'0\' has no effect. A hard\nreset will clear the register.\n0= Rx Buffer not updated\n1= Rx Buffer updated from new message"]
            #[inline(always)]
            pub fn nd(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Ndat2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Ndat2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ndat2 {
            #[inline(always)]
            fn default() -> Ndat2 {
                <crate::RegValueT<Ndat2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxf0C_SPEC;
        impl crate::sealed::RegSpec for Rxf0C_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx FIFO 0 Configuration"]
        pub type Rxf0C = crate::RegValueT<Rxf0C_SPEC>;

        impl Rxf0C {
            #[doc = "Rx FIFO 0 Start Address\nStart address of Rx FIFO 0 in Message RAM (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn f0sa(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Rxf0C_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Rxf0C_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Rx FIFO 0 Size\n0= No Rx FIFO 0\n1-64= Number of Rx FIFO 0 elements\n64= Values greater than 64 are interpreted as 64\nThe Rx FIFO 0 elements are indexed from 0 to F0S-1"]
            #[inline(always)]
            pub fn f0s(
                self,
            ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Rxf0C_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Rxf0C_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Watermark\n0= Watermark interrupt disabled\n1-64= Level for Rx FIFO 0 watermark interrupt (IR.RF0W)\n64= Watermark interrupt disabled"]
            #[inline(always)]
            pub fn f0wm(
                self,
            ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Rxf0C_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Rxf0C_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "FIFO 0 Operation Mode\nFIFO 0 can be operated in blocking or in overwrite mode (see Section 3.4.2).\n0= FIFO 0 blocking mode\n1= FIFO 0 overwrite mode"]
            #[inline(always)]
            pub fn f0om(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Rxf0C_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Rxf0C_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxf0C {
            #[inline(always)]
            fn default() -> Rxf0C {
                <crate::RegValueT<Rxf0C_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxf0S_SPEC;
        impl crate::sealed::RegSpec for Rxf0S_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx FIFO 0 Status"]
        pub type Rxf0S = crate::RegValueT<Rxf0S_SPEC>;

        impl Rxf0S {
            #[doc = "Rx FIFO 0 Fill Level\nNumber of elements stored in Rx FIFO 0, range 0 to 64.\nWhen the software reading the value immediately after writing to RXF0A.F0AI, this value should be read twice to ensure that the update is reflected."]
            #[inline(always)]
            pub fn f0fl(
                self,
            ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Rxf0S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Rxf0S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Get Index\nRx FIFO 0 read index pointer, range 0 to 63.\nThis field is updated by the software writing to RXF0A.F0AI.\nWhen the software reading the value immediately after writing to RXF0A.F0AI, this value should be read twice to ensure that the update is reflected."]
            #[inline(always)]
            pub fn f0gi(
                self,
            ) -> crate::common::RegisterField<8, 0x3f, 1, 0, u8, u8, Rxf0S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x3f,1,0,u8,u8,Rxf0S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Put Index\nRx FIFO 0 write index pointer, range 0 to 63."]
            #[inline(always)]
            pub fn f0pi(
                self,
            ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Rxf0S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x3f,1,0,u8,u8,Rxf0S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Full\n0= Rx FIFO 0 not full\n1= Rx FIFO 0 full"]
            #[inline(always)]
            pub fn f0f(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Rxf0S_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<24,1,0,Rxf0S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 0 Message Lost\nThis bit is a copy of interrupt flag IR.RF0L. When IR.RF0L is reset, this bit is also reset.\n0= No Rx FIFO 0 message lost\n1= Rx FIFO 0 message lost, also set after write attempt to Rx FIFO 0 of size zero"]
            #[inline(always)]
            pub fn rf0l(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Rxf0S_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<25,1,0,Rxf0S_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxf0S {
            #[inline(always)]
            fn default() -> Rxf0S {
                <crate::RegValueT<Rxf0S_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxf0A_SPEC;
        impl crate::sealed::RegSpec for Rxf0A_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx FIFO 0 Acknowledge"]
        pub type Rxf0A = crate::RegValueT<Rxf0A_SPEC>;

        impl Rxf0A {
            #[doc = "Rx FIFO 0 Acknowledge Index\nAfter the Host has read a message or a sequence of messages from Rx FIFO 0 it has to write the\n buffer index of the last element read from Rx FIFO 0 to F0AI. This will set the Rx FIFO 0 Get Index\n RXF0S.F0GI to F0AI + 1 and update the FIFO 0 Fill Level RXF0S.F0FL."]
            #[inline(always)]
            pub fn f0ai(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Rxf0A_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Rxf0A_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxf0A {
            #[inline(always)]
            fn default() -> Rxf0A {
                <crate::RegValueT<Rxf0A_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxbc_SPEC;
        impl crate::sealed::RegSpec for Rxbc_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx Buffer Configuration"]
        pub type Rxbc = crate::RegValueT<Rxbc_SPEC>;

        impl Rxbc {
            #[doc = "Rx Buffer Start Address\nConfigures the start address of the Rx Buffers section in the Message RAM (32-bit word address).\nAlso used to reference debug messages A,B,C."]
            #[inline(always)]
            pub fn rbsa(
                self,
            ) -> crate::common::RegisterField<2, 0x3fff, 1, 0, u16, u16, Rxbc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Rxbc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Rxbc {
            #[inline(always)]
            fn default() -> Rxbc {
                <crate::RegValueT<Rxbc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxf1C_SPEC;
        impl crate::sealed::RegSpec for Rxf1C_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx FIFO 1 Configuration"]
        pub type Rxf1C = crate::RegValueT<Rxf1C_SPEC>;

        impl Rxf1C {
            #[doc = "Rx FIFO 1 Start Address\nStart address of Rx FIFO 1 in Message RAM (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn f1sa(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Rxf1C_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Rxf1C_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Rx FIFO 1 Size\n0= No Rx FIFO 1\n1-64= Number of Rx FIFO 1 elements\n64= Values greater than 64 are interpreted as 64\nThe Rx FIFO 1 elements are indexed from 0 to F1S - 1"]
            #[inline(always)]
            pub fn f1s(
                self,
            ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Rxf1C_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Rxf1C_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Watermark\n0= Watermark interrupt disabled\n1-64= Level for Rx FIFO 1 watermark interrupt (IR.RF1W)\n64= Watermark interrupt disabled"]
            #[inline(always)]
            pub fn f1wm(
                self,
            ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Rxf1C_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Rxf1C_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "FIFO 1 Operation Mode\nFIFO 1 can be operated in blocking or in overwrite mode (see Section 3.4.2).\n0= FIFO 1 blocking mode\n1= FIFO 1 overwrite mode"]
            #[inline(always)]
            pub fn f1om(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Rxf1C_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Rxf1C_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxf1C {
            #[inline(always)]
            fn default() -> Rxf1C {
                <crate::RegValueT<Rxf1C_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxf1S_SPEC;
        impl crate::sealed::RegSpec for Rxf1S_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx FIFO 1 Status"]
        pub type Rxf1S = crate::RegValueT<Rxf1S_SPEC>;

        impl Rxf1S {
            #[doc = "Rx FIFO 1 Fill Level\nNumber of elements stored in Rx FIFO 1, range 0 to 64.\nWhen the software reading the value immediately after writing to RXF1A.F1AI, this value should be read twice to ensure that the update is reflected."]
            #[inline(always)]
            pub fn f1fl(
                self,
            ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Rxf1S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Rxf1S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Get Index\nRx FIFO 1 read index pointer, range 0 to 63.\nThis field is updated by the software writing to RXF1A.F1AI.\nWhen the software reading the value immediately after writing to RXF1A.F1AI, this value should be read twice to ensure that the update is reflected."]
            #[inline(always)]
            pub fn f1gi(
                self,
            ) -> crate::common::RegisterField<8, 0x3f, 1, 0, u8, u8, Rxf1S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x3f,1,0,u8,u8,Rxf1S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Put Index\nRx FIFO 1 write index pointer, range 0 to 63."]
            #[inline(always)]
            pub fn f1pi(
                self,
            ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Rxf1S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x3f,1,0,u8,u8,Rxf1S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Full\n0= Rx FIFO 1 not full\n1= Rx FIFO 1 full"]
            #[inline(always)]
            pub fn f1f(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Rxf1S_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<24,1,0,Rxf1S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Message Lost\nThis bit is a copy of interrupt flag IR.RF1L. When IR.RF1L is reset, this bit is also reset.\n0= No Rx FIFO 1 message lost\n1= Rx FIFO 1 message lost, also set after write attempt to Rx FIFO 1 of size zero"]
            #[inline(always)]
            pub fn rf1l(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Rxf1S_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<25,1,0,Rxf1S_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Debug Message Status\n00= Idle state, wait for reception of debug messages, DMA request is cleared\n01= Debug message A received\n10= Debug messages A, B received\n11= Debug messages A, B, C received, DMA request is set"]
            #[inline(always)]
            pub fn dms(
                self,
            ) -> crate::common::RegisterField<30, 0x3, 1, 0, u8, u8, Rxf1S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<30,0x3,1,0,u8,u8,Rxf1S_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxf1S {
            #[inline(always)]
            fn default() -> Rxf1S {
                <crate::RegValueT<Rxf1S_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxf1A_SPEC;
        impl crate::sealed::RegSpec for Rxf1A_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx FIFO 1 Acknowledge"]
        pub type Rxf1A = crate::RegValueT<Rxf1A_SPEC>;

        impl Rxf1A {
            #[doc = "Rx FIFO 1 Acknowledge Index\nAfter the Host has read a message or a sequence of messages from Rx FIFO 1 it has to write the\n buffer index of the last element read from Rx FIFO 1 to F1AI. This will set the Rx FIFO 1 Get Index\n RXF1S.F1GI to F1AI + 1 and update the FIFO 1 Fill Level RXF1S.F1FL."]
            #[inline(always)]
            pub fn f1ai(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Rxf1A_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Rxf1A_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxf1A {
            #[inline(always)]
            fn default() -> Rxf1A {
                <crate::RegValueT<Rxf1A_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rxesc_SPEC;
        impl crate::sealed::RegSpec for Rxesc_SPEC {
            type DataType = u32;
        }

        #[doc = "Rx Buffer / FIFO Element Size Configuration"]
        pub type Rxesc = crate::RegValueT<Rxesc_SPEC>;

        impl Rxesc {
            #[doc = "Rx FIFO 0 Data Field Size\n000= 8 byte data field\n001= 12 byte data field\n010= 16 byte data field\n011= 20 byte data field\n100= 24 byte data field\n101= 32 byte data field\n110= 48 byte data field\n111= 64 byte data field"]
            #[inline(always)]
            pub fn f0ds(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Rxesc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Rxesc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx FIFO 1 Data Field Size\n000= 8 byte data field\n001= 12 byte data field\n010= 16 byte data field\n011= 20 byte data field\n100= 24 byte data field\n101= 32 byte data field\n110= 48 byte data field\n111= 64 byte data field"]
            #[inline(always)]
            pub fn f1ds(
                self,
            ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Rxesc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0x7,1,0,u8,u8,Rxesc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Rx Buffer Data Field Size\n000= 8 byte data field\n001= 12 byte data field\n010= 16 byte data field\n011= 20 byte data field\n100= 24 byte data field\n101= 32 byte data field\n110= 48 byte data field\n111= 64 byte data field"]
            #[inline(always)]
            pub fn rbds(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Rxesc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Rxesc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rxesc {
            #[inline(always)]
            fn default() -> Rxesc {
                <crate::RegValueT<Rxesc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbc_SPEC;
        impl crate::sealed::RegSpec for Txbc_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Configuration"]
        pub type Txbc = crate::RegValueT<Txbc_SPEC>;

        impl Txbc {
            #[doc = "Tx Buffers Start Address\nStart address of Tx Buffers section in Message RAM (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn tbsa(
                self,
            ) -> crate::common::RegisterField<2, 0x3fff, 1, 0, u16, u16, Txbc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Txbc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Number of Dedicated Transmit Buffers\n0= No Dedicated Tx Buffers\n1-32= Number of Dedicated Tx Buffers\n32= Values greater than 32 are interpreted as 32"]
            #[inline(always)]
            pub fn ndtb(
                self,
            ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Txbc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x3f,1,0,u8,u8,Txbc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Transmit FIFO/Queue Size\n0= No Tx FIFO/Queue\n1-32= Number of Tx Buffers used for Tx FIFO/Queue\n32= Values greater than 32 are interpreted as 32"]
            #[inline(always)]
            pub fn tfqs(
                self,
            ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, Txbc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0x3f,1,0,u8,u8,Txbc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx FIFO/Queue Mode\n0= Tx FIFO operation\n1= Tx Queue operation"]
            #[inline(always)]
            pub fn tfqm(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Txbc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,Txbc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Txbc {
            #[inline(always)]
            fn default() -> Txbc {
                <crate::RegValueT<Txbc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txfqs_SPEC;
        impl crate::sealed::RegSpec for Txfqs_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx FIFO/Queue Status"]
        pub type Txfqs = crate::RegValueT<Txfqs_SPEC>;

        impl Txfqs {
            #[doc = "Tx FIFO Free Level\nNumber of consecutive free Tx FIFO elements starting from TFGI, range 0 to 32. Read as zero when\nTx Queue operation is configured (TXBC.TFQM = \'1\')"]
            #[inline(always)]
            pub fn tffl(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Txfqs_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Txfqs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Tx FIFO Get Index\nTx FIFO read index pointer, range 0 to 31. Read as zero when Tx Queue operation is configured\nTXBC.TFQM = \'1\')."]
            #[inline(always)]
            pub fn tfgi(
                self,
            ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Txfqs_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x1f,1,0,u8,u8,Txfqs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Tx FIFO/Queue Put Index\nTx FIFO/Queue write index pointer, range 0 to 31."]
            #[inline(always)]
            pub fn tfqpi(
                self,
            ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, Txfqs_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x1f,1,0,u8,u8,Txfqs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Tx FIFO/Queue Full\n0= Tx FIFO/Queue not full\n1= Tx FIFO/Queue full"]
            #[inline(always)]
            pub fn tfqf(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, Txfqs_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<21,1,0,Txfqs_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Txfqs {
            #[inline(always)]
            fn default() -> Txfqs {
                <crate::RegValueT<Txfqs_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txesc_SPEC;
        impl crate::sealed::RegSpec for Txesc_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Element Size Configuration"]
        pub type Txesc = crate::RegValueT<Txesc_SPEC>;

        impl Txesc {
            #[doc = "Tx Buffer Data Field Size\n000= 8 byte data field\n001= 12 byte data field\n010= 16 byte data field\n011= 20 byte data field\n100= 24 byte data field\n101= 32 byte data field\n110= 48 byte data field\n111= 64 byte data field"]
            #[inline(always)]
            pub fn tbds(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Txesc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Txesc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Txesc {
            #[inline(always)]
            fn default() -> Txesc {
                <crate::RegValueT<Txesc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbrp_SPEC;
        impl crate::sealed::RegSpec for Txbrp_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Request Pending"]
        pub type Txbrp = crate::RegValueT<Txbrp_SPEC>;

        impl Txbrp {
            #[doc = "Transmission Request Pending\nEach Tx Buffer has its own Transmission Request Pending bit. The bits are set via register TXBAR.\nThe bits are reset after a requested transmission has completed or has been cancelled via register\nTXBCR.\nTXBRP bits are set only for those Tx Buffers configured via TXBC. After a TXBRP bit has been set,\na Tx scan (see Section 3.5, Tx Handling) is started to check for the pending Tx request with the\nhighest priority (Tx Buffer with lowest Message ID).\nA cancellation request resets the corresponding transmission request pending bit of register\nTXBRP. In case a transmission has already been started when a cancellation is requested, this is\ndone at the end of the transmission, regardless whether the transmission was successful or not. The\ncancellation request bits are reset directly after the corresponding TXBRP bit has been reset.\nAfter a cancellation has been requested, a finished cancellation is signaled via TXBCF\nafter successful transmission together with the corresponding TXBTO bit\nwhen the transmission has not yet been started at the point of cancellation\nwhen the transmission has been aborted due to lost arbitration\nwhen an error occurred during frame transmission\nIn DAR mode all transmissions are automatically cancelled if they are not successful. The\ncorresponding TXBCF bit is set for all unsuccessful transmissions.\n0= No transmission request pending\n1= Transmission request pending"]
            #[inline(always)]
            pub fn trp(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbrp_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbrp_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbrp {
            #[inline(always)]
            fn default() -> Txbrp {
                <crate::RegValueT<Txbrp_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbar_SPEC;
        impl crate::sealed::RegSpec for Txbar_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Add Request"]
        pub type Txbar = crate::RegValueT<Txbar_SPEC>;

        impl Txbar {
            #[doc = "Add Request\nEach Tx Buffer has its own Add Request bit. Writing a \'1\' will set the corresponding Add Request\nbit; writing a \'0\' has no impact. This enables the Host to set transmission requests for multiple Tx\nBuffers with one write to TXBAR. TXBAR bits are set only for those Tx Buffers configured via TXBC.\nWhen no Tx scan is running, the bits are reset immediately, else the bits remain set until the Tx scan\nprocess has completed.\n0= No transmission request added\n1= Transmission requested added"]
            #[inline(always)]
            pub fn ar(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbar_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbar_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbar {
            #[inline(always)]
            fn default() -> Txbar {
                <crate::RegValueT<Txbar_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbcr_SPEC;
        impl crate::sealed::RegSpec for Txbcr_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Cancellation Request"]
        pub type Txbcr = crate::RegValueT<Txbcr_SPEC>;

        impl Txbcr {
            #[doc = "Cancellation Request\nEach Tx Buffer has its own Cancellation Request bit. Writing a \'1\' will set the corresponding\nCancellation Request bit; writing a \'0\' has no impact. This enables the Host to set cancellation\nrequests for multiple Tx Buffers with one write to TXBCR. TXBCR bits are set only for those Tx\nBuffers configured via TXBC. The bits remain set until the corresponding bit of TXBRP is reset.\n0= No cancellation pending\n1= Cancellation pending"]
            #[inline(always)]
            pub fn cr(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbcr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbcr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbcr {
            #[inline(always)]
            fn default() -> Txbcr {
                <crate::RegValueT<Txbcr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbto_SPEC;
        impl crate::sealed::RegSpec for Txbto_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Transmission Occurred"]
        pub type Txbto = crate::RegValueT<Txbto_SPEC>;

        impl Txbto {
            #[doc = "Transmission Occurred\nEach Tx Buffer has its own Transmission Occurred bit. The bits are set when the corresponding\nTXBRP bit is cleared after a successful transmission. The bits are reset when a new transmission\nis requested by writing a \'1\' to the corresponding bit of register TXBAR.\n0= No transmission occurred\n1= Transmission occurred"]
            #[inline(always)]
            pub fn to(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbto_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbto_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbto {
            #[inline(always)]
            fn default() -> Txbto {
                <crate::RegValueT<Txbto_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbcf_SPEC;
        impl crate::sealed::RegSpec for Txbcf_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Cancellation Finished"]
        pub type Txbcf = crate::RegValueT<Txbcf_SPEC>;

        impl Txbcf {
            #[doc = "Cancellation Finished\nEach Tx Buffer has its own Cancellation Finished bit. The bits are set when the corresponding\nTXBRP bit is cleared after a cancellation was requested via TXBCR. In case the corresponding\nTXBRP bit was not set at the point of cancellation, CF is set immediately. The bits are reset when a\nnew transmission is requested by writing a \'1\' to the corresponding bit of register TXBAR.\n0= No transmit buffer cancellation\n1= Transmit buffer cancellation finished"]
            #[inline(always)]
            pub fn cf(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbcf_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbcf_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbcf {
            #[inline(always)]
            fn default() -> Txbcf {
                <crate::RegValueT<Txbcf_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbtie_SPEC;
        impl crate::sealed::RegSpec for Txbtie_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Transmission Interrupt Enable"]
        pub type Txbtie = crate::RegValueT<Txbtie_SPEC>;

        impl Txbtie {
            #[doc = "Transmission Interrupt Enable\nEach Tx Buffer has its own Transmission Interrupt Enable bit.\n0= Transmission interrupt disabled\n1= Transmission interrupt enable"]
            #[inline(always)]
            pub fn tie(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbtie_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbtie_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbtie {
            #[inline(always)]
            fn default() -> Txbtie {
                <crate::RegValueT<Txbtie_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txbcie_SPEC;
        impl crate::sealed::RegSpec for Txbcie_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Buffer Cancellation Finished Interrupt Enable"]
        pub type Txbcie = crate::RegValueT<Txbcie_SPEC>;

        impl Txbcie {
            #[doc = "Cancellation Finished Interrupt Enable\nEach Tx Buffer has its own Cancellation Finished Interrupt Enable bit.\n0= Cancellation finished interrupt disabled\n1= Cancellation finished interrupt enabled"]
            #[inline(always)]
            pub fn cfie(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Txbcie_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Txbcie_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Txbcie {
            #[inline(always)]
            fn default() -> Txbcie {
                <crate::RegValueT<Txbcie_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txefc_SPEC;
        impl crate::sealed::RegSpec for Txefc_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Event FIFO Configuration"]
        pub type Txefc = crate::RegValueT<Txefc_SPEC>;

        impl Txefc {
            #[doc = "Event FIFO Start Address\nStart address of Tx Event FIFO in Message RAM (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn efsa(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Txefc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Txefc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Event FIFO Size\n0= Tx Event FIFO disabled\n1-32= Number of Tx Event FIFO elements\n32= Values greater than 32 are interpreted as 32\nThe Tx Event FIFO elements are indexed from 0 to EFS-1"]
            #[inline(always)]
            pub fn efs(
                self,
            ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Txefc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x3f,1,0,u8,u8,Txefc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Event FIFO Watermark\n0= Watermark interrupt disabled\n1-32= Level for Tx Event FIFO watermark interrupt (IR.TEFW)\n32= Watermark interrupt disabled"]
            #[inline(always)]
            pub fn efwm(
                self,
            ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, Txefc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0x3f,1,0,u8,u8,Txefc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Txefc {
            #[inline(always)]
            fn default() -> Txefc {
                <crate::RegValueT<Txefc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txefs_SPEC;
        impl crate::sealed::RegSpec for Txefs_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Event FIFO Status"]
        pub type Txefs = crate::RegValueT<Txefs_SPEC>;

        impl Txefs {
            #[doc = "Event FIFO Fill Level\nNumber of elements stored in Tx Event FIFO, range 0 to 32.\nWhen the software reading the value immediately after writing to TXEFA.EFAI, this value should be read twice to ensure that the update is reflected."]
            #[inline(always)]
            pub fn effl(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Txefs_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Txefs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Event FIFO Get Index\nTx Event FIFO read index pointer, range 0 to 31.\nThis field is updated by the software writing to TXEFA.EFAI.\nWhen the software reading the value immediately after writing to TXEFA.EFAI, this value should be read twice to ensure that the update is reflected."]
            #[inline(always)]
            pub fn efgi(
                self,
            ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Txefs_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x1f,1,0,u8,u8,Txefs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Event FIFO Put Index\nTx Event FIFO write index pointer, range 0 to 31."]
            #[inline(always)]
            pub fn efpi(
                self,
            ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, Txefs_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x1f,1,0,u8,u8,Txefs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Event FIFO Full\n0= Tx Event FIFO not full\n1= Tx Event FIFO full"]
            #[inline(always)]
            pub fn eff(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Txefs_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<24,1,0,Txefs_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Tx Event FIFO Element Lost\nThis bit is a copy of interrupt flag IR.TEFL. When IR.TEFL is reset, this bit is also reset.\n0= No Tx Event FIFO element lost\n1= Tx Event FIFO element lost, also set after write attempt to Tx Event FIFO of size zero."]
            #[inline(always)]
            pub fn tefl(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Txefs_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<25,1,0,Txefs_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Txefs {
            #[inline(always)]
            fn default() -> Txefs {
                <crate::RegValueT<Txefs_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Txefa_SPEC;
        impl crate::sealed::RegSpec for Txefa_SPEC {
            type DataType = u32;
        }

        #[doc = "Tx Event FIFO Acknowledge"]
        pub type Txefa = crate::RegValueT<Txefa_SPEC>;

        impl Txefa {
            #[doc = "Event FIFO Acknowledge Index\nAfter the Host has read an element or a sequence of elements from the Tx Event FIFO it has to write\nthe index of the last element read from Tx Event FIFO to EFAI. This will set the Tx Event FIFO Get\nIndex TXEFS.EFGI to EFAI + 1 and update the Event FIFO Fill Level TXEFS.EFFL."]
            #[inline(always)]
            pub fn efai(
                self,
            ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Txefa_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Txefa_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Txefa {
            #[inline(always)]
            fn default() -> Txefa {
                <crate::RegValueT<Txefa_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tttmc_SPEC;
        impl crate::sealed::RegSpec for Tttmc_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Trigger Memory Configuration"]
        pub type Tttmc = crate::RegValueT<Tttmc_SPEC>;

        impl Tttmc {
            #[doc = "Trigger Memory Start Address\nStart address of Trigger Memory in Message RAM (32-bit word address, see Figure 2)."]
            #[inline(always)]
            pub fn tmsa(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Tttmc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Tttmc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Trigger Memory Elements\n0= No Trigger Memory\n1-64= Number of Trigger Memory elements\n64= Values greater than 64 are interpreted as 64"]
            #[inline(always)]
            pub fn tme(
                self,
            ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Tttmc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Tttmc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Tttmc {
            #[inline(always)]
            fn default() -> Tttmc {
                <crate::RegValueT<Tttmc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttrmc_SPEC;
        impl crate::sealed::RegSpec for Ttrmc_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Reference Message Configuration"]
        pub type Ttrmc = crate::RegValueT<Ttrmc_SPEC>;

        impl Ttrmc {
            #[doc = "Reference Identifier\nIdentifier transmitted with reference message and used for reference message filtering. Standard or\nextended reference identifier depending on bit XTD. A standard identifier has to be written to\nID\\[28:18\\]."]
            #[inline(always)]
            pub fn rid(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                Ttrmc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Ttrmc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Extended Identifier\n0= 11-bit standard identifier\n1= 29-bit extended identifier"]
            #[inline(always)]
            pub fn xtd(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Ttrmc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,Ttrmc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Reference Message Payload Select\nIgnored in case of time slaves.\n0= Reference message has no additional payload\n1= The following elements are taken from Tx Buffer 0:\nMessage Marker MM, Event FIFO Control EFC, Data Length Code DLC, Data Bytes DB\nLevel 1: bytes 2-8, Level 0,2: bytes 5-8)"]
            #[inline(always)]
            pub fn rmps(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ttrmc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ttrmc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttrmc {
            #[inline(always)]
            fn default() -> Ttrmc {
                <crate::RegValueT<Ttrmc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttocf_SPEC;
        impl crate::sealed::RegSpec for Ttocf_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Operation Configuration"]
        pub type Ttocf = crate::RegValueT<Ttocf_SPEC>;

        impl Ttocf {
            #[doc = "Operation Mode\n00= Event-driven CAN communication, default\n01= TTCAN level 1\n10= TTCAN level 2\n11= TTCAN level 0"]
            #[inline(always)]
            pub fn om(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Gap Enable\n0= Strictly time-triggered operation\n1= External event-synchronized time-triggered operation"]
            #[inline(always)]
            pub fn gen(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Time Master\n0= Time Master function disabled\n1= Potential Time Master"]
            #[inline(always)]
            pub fn tm(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "LD of Synchronization Deviation Limit\nThe Synchronization Deviation Limit SDL is configured by its dual logarithm LDSDL with SDL =\n2(LDSDL + 5). It should not exceed the clock tolerance given by the CAN bit timing configuration.\n0x0-7 LD of Synchronization Deviation Limit (SDL <= 32...4096)"]
            #[inline(always)]
            pub fn ldsdl(
                self,
            ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<5,0x7,1,0,u8,u8,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Initial Reference Trigger Offset\n0x00-7F Positive offset, range from 0 to 127"]
            #[inline(always)]
            pub fn irto(
                self,
            ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable External Clock Synchronization\nIf enabled, TUR configuration (TURCF.NCL only) may be updated during TTCAN operation.\n0= External clock synchronization in TTCAN Level 0,2 disabled\n1= External clock synchronization in TTCAN Level 0,2 enabled"]
            #[inline(always)]
            pub fn eecs(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Application Watchdog Limit\nThe application watchdog can be disabled by programming AWL to 0x00.\n0x00-FF Maximum time after which the application has to serve the application watchdog.\nThe application watchdog is incremented once each 256 NTUs."]
            #[inline(always)]
            pub fn awl(
                self,
            ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xff,1,0,u8,u8,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable Global Time Filtering\n0= Global time filtering in TTCAN Level 0,2 is disabled\n1= Global time filtering in TTCAN Level 0,2 is enabled"]
            #[inline(always)]
            pub fn egtf(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable Clock Calibration\n0= Automatic clock calibration in TTCAN Level 0,2 is disabled\n1= Automatic clock calibration in TTCAN Level 0,2 is enabled"]
            #[inline(always)]
            pub fn ecc(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Event Trigger Polarity\n0= Rising edge trigger\n1= Falling edge trigger"]
            #[inline(always)]
            pub fn evtp(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, Ttocf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,Ttocf_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttocf {
            #[inline(always)]
            fn default() -> Ttocf {
                <crate::RegValueT<Ttocf_SPEC> as RegisterValue<_>>::new(65536)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttmlm_SPEC;
        impl crate::sealed::RegSpec for Ttmlm_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Matrix Limits"]
        pub type Ttmlm = crate::RegValueT<Ttmlm_SPEC>;

        impl Ttmlm {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn ccm(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Ttmlm_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Ttmlm_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn css(
                self,
            ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Ttmlm_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<6,0x3,1,0,u8,u8,Ttmlm_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Enable Window\n0x0-F Length of Tx enable window, 1-16 NTU cycles"]
            #[inline(always)]
            pub fn txew(
                self,
            ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Ttmlm_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xf,1,0,u8,u8,Ttmlm_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Expected Number of Tx Triggers\n0x000-FFF Expected number of Tx Triggers in one Matrix Cycle"]
            #[inline(always)]
            pub fn entt(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Ttmlm_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttmlm_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ttmlm {
            #[inline(always)]
            fn default() -> Ttmlm {
                <crate::RegValueT<Ttmlm_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Turcf_SPEC;
        impl crate::sealed::RegSpec for Turcf_SPEC {
            type DataType = u32;
        }

        #[doc = "TUR Configuration"]
        pub type Turcf = crate::RegValueT<Turcf_SPEC>;

        impl Turcf {
            #[doc = "Numerator Configuration Low\nWrite access to the TUR Numerator Configuration Low is only possible during configuration with\nTURCF.ELT = \'0\' or if TTOCF.EECS (external clock synchronization enabled) is set. When a new\nvalue for NCL is written outside TT Configuration Mode, the new value takes effect when\nTTOST.WECS is cleared to \'0\'. NCL is locked TTOST.WECS is \'1\'.\n0x0000-FFFF Numerator Configuration Low"]
            #[inline(always)]
            pub fn ncl(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Turcf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Turcf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Denominator Configuration\n0x0000 Illegal value\n0x0001-3FFF Denominator Configuration"]
            #[inline(always)]
            pub fn dc(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3fff,
                1,
                0,
                u16,
                u16,
                Turcf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Turcf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable Local Time\n0= Local time is stopped, default\n1= Local time is enabled"]
            #[inline(always)]
            pub fn elt(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Turcf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Turcf_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Turcf {
            #[inline(always)]
            fn default() -> Turcf {
                <crate::RegValueT<Turcf_SPEC> as RegisterValue<_>>::new(268435456)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttocn_SPEC;
        impl crate::sealed::RegSpec for Ttocn_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Operation Control"]
        pub type Ttocn = crate::RegValueT<Ttocn_SPEC>;

        impl Ttocn {
            #[doc = "Set Global time\nWriting a \'1\' to SGT sets TTOST.WGDT if the node is the actual Time Master. SGT is reset after one\nHost clock period. The global time preset takes effect when the node transmits the next reference\nmessage with the Master_Ref_Mark modified by the preset value written to TTGTP."]
            #[inline(always)]
            pub fn sgt(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "External Clock Synchronization\nWriting a \'1\' to ECS sets TTOST.WECS if the node is the actual Time Master. ECS is reset after one\nHost clock period. The external clock synchronization takes effect at the start of the next basic cycle."]
            #[inline(always)]
            pub fn ecs(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop Watch Polarity\n0= Rising edge trigger\n1= Falling edge trigger"]
            #[inline(always)]
            pub fn swp(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop Watch Source\n00= Stop Watch disabled\n01= Actual value of cycle time is copied to TTCPT.SWV\n10= Actual value of local time is copied to TTCPT.SWV\n11= Actual value of global time is copied to TTCPT.SWV"]
            #[inline(always)]
            pub fn sws(
                self,
            ) -> crate::common::RegisterField<3, 0x3, 1, 0, u8, u8, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<3,0x3,1,0,u8,u8,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Register Time Mark Interrupt Pulse Enable\nRegister time mark interrupts are configured by register TTTMK. A register time mark interrupt pulse\nwith the length of one NTU is generated when the time referenced by TTOCN.TMC (cycle, local, or\nglobal) equals TTTMK.TM, independent of the synchronization state.\n0= Register Time Mark Interrupt output m_ttcan_rtp disabled\n1= Register Time Mark Interrupt output m_ttcan_rtp enabled"]
            #[inline(always)]
            pub fn rtie(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Register Time Mark Compare\n00= No Register Time Mark Interrupt generated\n01= Register Time Mark Interrupt if Time Mark = cycle time\n10= Register Time Mark Interrupt if Time Mark = local time\n11= Register Time Mark Interrupt if Time Mark = global time"]
            #[inline(always)]
            pub fn tmc(
                self,
            ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<6,0x3,1,0,u8,u8,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Trigger Time Mark Interrupt Pulse Enable\nExternal time mark events are configured by trigger memory element TMEX (see Section 2.4.7). A\ntrigger time mark interrupt pulse is generated when the trigger memory element becomes active,\nand the M_TTCAN is in synchronization state In_Schedule or In_Gap.\n0= Trigger Time Mark Interrupt output m_ttcan_tmp disabled\n1= Trigger Time Mark Interrupt output m_ttcan_tmp enabled"]
            #[inline(always)]
            pub fn ttie(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Gap Control Select\n0= Gap control independent from m_ttcan_evt\n1= Gap control by input pin m_ttcan_evt"]
            #[inline(always)]
            pub fn gcs(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Finish Gap\nSet by the CPU, reset by each reference message\n0= No reference message requested\n1= Application requested start of reference message"]
            #[inline(always)]
            pub fn fgp(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Time Mark Gap\n0= Reset by each reference message\n1= Next reference message started when Register Time Mark interrupt TTIR.RTMI is activated"]
            #[inline(always)]
            pub fn tmg(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Next is Gap\nThis bit can only be set when the M_TTCAN is the actual Time Master and when it is configured for\nexternal event-synchronized time-triggered operation (TTOCF.GEN = \'1\')\n0= No action, reset by reception of any reference message\n1= Transmit next reference message with Next_is_Gap = \'1\'"]
            #[inline(always)]
            pub fn nig(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "External Synchronization Control\nIf enabled the M_TTCAN synchronizes its cycle time phase to an external event signaled by a rising\nedge at pin m_ttcan_evt (see Section 4.11).\n0= External synchronization disabled\n1= External synchronization enabled"]
            #[inline(always)]
            pub fn escn(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ttocn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ttocn_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "TT Operation Control Register Locked\nSet by a write access to register TTOCN. Reset when the updated configuration has been\nsynchronized into the CAN clock domain.\n0= Write access to TTOCN enabled\n1= Write access to TTOCN locked"]
            #[inline(always)]
            pub fn lckc(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ttocn_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ttocn_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttocn {
            #[inline(always)]
            fn default() -> Ttocn {
                <crate::RegValueT<Ttocn_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttgtp_SPEC;
        impl crate::sealed::RegSpec for Ttgtp_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Global Time Preset"]
        pub type Ttgtp = crate::RegValueT<Ttgtp_SPEC>;

        impl Ttgtp {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn tp(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Ttgtp_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttgtp_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle Time Target Phase\nCTP is write-protected while TTOCN.ESCN or TTOST.SPL are set (see Section 4.11).\n0x0000-FFFF Defines target value of cycle time when a rising edge of m_ttcan_evt is expected"]
            #[inline(always)]
            pub fn ctp(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Ttgtp_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttgtp_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ttgtp {
            #[inline(always)]
            fn default() -> Ttgtp {
                <crate::RegValueT<Ttgtp_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Tttmk_SPEC;
        impl crate::sealed::RegSpec for Tttmk_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Time Mark"]
        pub type Tttmk = crate::RegValueT<Tttmk_SPEC>;

        impl Tttmk {
            #[doc = "Time Mark\n0x0000-FFFF Time Mark"]
            #[inline(always)]
            pub fn tm_(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                Tttmk_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Tttmk_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Time Mark Cycle Code\nCycle count for which the time mark is valid.\n0b000000x valid for all cycles\n0b000001c valid every second cycle at cycle count mod2 = c\n0b00001cc valid every fourth cycle at cycle count mod4 = cc\n0b0001ccc valid every eighth cycle at cycle count mod8 = ccc\n0b001cccc valid every sixteenth cycle at cycle count mod16 = cccc\n0b01ccccc valid every thirty-second cycle at cycle count mod32 = ccccc\n0b1cccccc valid every sixty-fourth cycle at cycle count mod64 = cccccc"]
            #[inline(always)]
            pub fn ticc(
                self,
            ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Tttmk_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Tttmk_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "TT Time Mark Register Locked\nAlways set by a write access to registers TTOCN. Set by write access to register TTTMK when\nTTOCN.TMC != \'00\'. Reset when the registers have been synchronized into the CAN clock domain.\n0= Write access to TTTMK enabled\n1= Write access to TTTMK locked"]
            #[inline(always)]
            pub fn lckm(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Tttmk_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,Tttmk_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Tttmk {
            #[inline(always)]
            fn default() -> Tttmk {
                <crate::RegValueT<Tttmk_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttir_SPEC;
        impl crate::sealed::RegSpec for Ttir_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Interrupt Register"]
        pub type Ttir = crate::RegValueT<Ttir_SPEC>;

        impl Ttir {
            #[doc = "Start of Basic Cycle\n0= No Basic Cycle started since bit has been reset\n1= Basic Cycle started"]
            #[inline(always)]
            pub fn sbc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start of Matrix Cycle\n0= No Matrix Cycle started since bit has been reset\n1= Matrix Cycle started"]
            #[inline(always)]
            pub fn smc(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Change of Synchronization Mode\n0= No change in master to slave relation or schedule synchronization\n1= Master to slave relation or schedule synchronization changed,\nalso set when TTOST.SPL is reset"]
            #[inline(always)]
            pub fn csm_(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start of Gap\n0= No reference message seen with Next_is_Gap bit set\n1= Reference message with Next_is_Gap bit set becomes valid"]
            #[inline(always)]
            pub fn sog(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Register Time Mark Interrupt\nSet when time referenced by TTOCN.TMC (cycle, local, or global) equals TTTMK.TM, independent\nof the synchronization state.\n0= Time mark not reached\n1= Time mark reached"]
            #[inline(always)]
            pub fn rtmi(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Trigger Time Mark Event Internal\nInternal time mark events are configured by trigger memory element TMIN (see Section 2.4.7). Set\nwhen the trigger memory element becomes active, and the M_TTCAN is in synchronization state\nIn_Gap or In_Schedule.\n0= Time mark not reached\n1= Time mark reached (Level 0: cycle time TTOCF.IRTO * 0x200)"]
            #[inline(always)]
            pub fn ttmi(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop Watch Event\n0= No rising/falling edge at stop watch trigger pin m_ttcan_swt detected\n1= Rising/falling edge at stop watch trigger pin m_ttcan_swt detected"]
            #[inline(always)]
            pub fn swe(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Wrap\n0= No global time wrap occurred\n1= Global time wrap from 0xFFFF to 0x0000 occurred"]
            #[inline(always)]
            pub fn gtw(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Discontinuity\n0= No discontinuity of global time\n1= Discontinuity of global time"]
            #[inline(always)]
            pub fn gtd(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Error\nSynchronization deviation SD exceeds limit specified by TTOCF.LDSDL, TTCAN Level 0,2 only.\n0= Synchronization deviation within limit\n1= Synchronization deviation exceeded limit"]
            #[inline(always)]
            pub fn gte(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Count Underflow\n0= Number of Tx Trigger as expected\n1= Less Tx trigger than expected in one matrix cycle"]
            #[inline(always)]
            pub fn txu(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Count Overflow\n0= Number of Tx Trigger as expected\n1= More Tx trigger than expected in one matrix cycle"]
            #[inline(always)]
            pub fn txo(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Scheduling Error 1\n0= No scheduling error 1\n1= Scheduling error 1 occurred"]
            #[inline(always)]
            pub fn se1(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Scheduling Error 2\n0= No scheduling error 2\n1= Scheduling error 2 occurred"]
            #[inline(always)]
            pub fn se2(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Error Level Changed\nNot set when error level changed during initialization.\n0= No change in error level\n1= Error level changed"]
            #[inline(always)]
            pub fn elc(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Initialization Watch Trigger\nThe initialization is restarted by resetting IWT.\n0= No missing reference message during system startup\n1= No system startup due to missing reference message"]
            #[inline(always)]
            pub fn iwt(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Watch Trigger\n0= No missing reference message\n1= Missing reference message (Level 0: cycle time 0xFF00)"]
            #[inline(always)]
            pub fn wt(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Application Watchdog\n0= Application watchdog served in time\n1= Application watchdog not served in time"]
            #[inline(always)]
            pub fn aw(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Configuration Error\nTrigger out of order.\n0= No error found in trigger list\n1= Error found in trigger list"]
            #[inline(always)]
            pub fn cer(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ttir_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ttir_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttir {
            #[inline(always)]
            fn default() -> Ttir {
                <crate::RegValueT<Ttir_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttie_SPEC;
        impl crate::sealed::RegSpec for Ttie_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Interrupt Enable"]
        pub type Ttie = crate::RegValueT<Ttie_SPEC>;

        impl Ttie {
            #[doc = "Start of Basic Cycle Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn sbce(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start of Matrix Cycle Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn smce(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Change of Synchronization Mode Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn csme(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start of Gap Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn soge(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Register Time Mark Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn rtmie(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Trigger Time Mark Event Internal Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn ttmie(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop Watch Event Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn swee(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Wrap Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn gtwe(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Discontinuity Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn gtde(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Error Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn gtee(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Count Underflow Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn txue(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Count Overflow Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn txoe(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Scheduling Error 1 Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn se1e(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Scheduling Error 2 Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn se2e(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Change Error Level Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn elce(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Initialization Watch Trigger Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn iwte(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Watch Trigger Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn wte(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Application Watchdog Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn awe_(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Configuration Error Interrupt Enable\n0= Interrupt Disabled\n1= Interrupt Enabled"]
            #[inline(always)]
            pub fn cere(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ttie_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ttie_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttie {
            #[inline(always)]
            fn default() -> Ttie {
                <crate::RegValueT<Ttie_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttils_SPEC;
        impl crate::sealed::RegSpec for Ttils_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Interrupt Line Select"]
        pub type Ttils = crate::RegValueT<Ttils_SPEC>;

        impl Ttils {
            #[doc = "Start of Basic Cycle Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn sbcl(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start of Matrix Cycle Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn smcl(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Change of Synchronization Mode Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn csml(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start of Gap Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn sogl(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Register Time Mark Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn rtmil(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Trigger Time Mark Event Internal Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn ttmil(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop Watch Event Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn swel(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Wrap Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn gtwl(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Discontinuity Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn gtdl(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global Time Error Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn gtel(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Count Underflow Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn txul(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Tx Count Overflow Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn txol(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Scheduling Error 1 Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn se1l(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Scheduling Error 2 Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn se2l(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Change Error Level Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn elcl(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Initialization Watch Trigger Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn iwtl(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Watch Trigger Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn wtl(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Application Watchdog Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn awl_(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Configuration Error Interrupt Select\n0= Assign to interrupt  enabled by ILE.EINT0\n1= Assign to interrupt enabled by ILE.EINT1"]
            #[inline(always)]
            pub fn cerl(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ttils_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ttils_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttils {
            #[inline(always)]
            fn default() -> Ttils {
                <crate::RegValueT<Ttils_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttost_SPEC;
        impl crate::sealed::RegSpec for Ttost_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Operation Status"]
        pub type Ttost = crate::RegValueT<Ttost_SPEC>;

        impl Ttost {
            #[doc = "Error Level\n00= Severity 0 - No Error\n01= Severity 1 - Warning\n10= Severity 2 - Error\n11= Severity 3 - Severe Error"]
            #[inline(always)]
            pub fn el(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Master State\n00= Master_Off, no master properties relevant\n01= Operating as Time Slave\n10= Operating as Backup Time Master\n11= Operating as current Time Master"]
            #[inline(always)]
            pub fn ms(
                self,
            ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<2,0x3,1,0,u8,u8,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Synchronization State\n00= Out of Synchronization\n01= Synchronizing to TTCAN communication\n10= Schedule suspended by Gap (In_Gap)\n11= Synchronized to schedule (In_Schedule)"]
            #[inline(always)]
            pub fn sys(
                self,
            ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<4,0x3,1,0,u8,u8,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quality of Global Time Phase\nOnly relevant in TTCAN Level 0 and Level 2, otherwise fixed to \'0\'.\n0= Global time not valid\n1= Global time in phase with Time Master"]
            #[inline(always)]
            pub fn qgtp(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quality of Clock Speed\nOnly relevant in TTCAN Level 0 and Level 2, otherwise fixed to \'1\'.\n0= Local clock speed not synchronized to Time Master clock speed\n1= Synchronization Deviation <= SDL"]
            #[inline(always)]
            pub fn qcs(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Reference Trigger Offset\nThe Reference Trigger Offset value is a signed integer with a range from -127 (0x81) to 127 (0x7F).\nThere is no notification when the lower limit of -127 is reached. In case the M_TTCAN becomes\nTime Master (MS\\[1:0\\] = \'11\'), the reset of RTO is delayed due to synchronization between Host and\nCAN clock domain. For time slaves the value configured by TTOCF.IRTO is read.\n0x00-FF Actual Reference Trigger offset value"]
            #[inline(always)]
            pub fn rto(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Wait for Global Time Discontinuity\n0= No global time preset pending\n1= Node waits for the global time preset to take effect. The bit is reset when the node has transmitted\na reference message with Disc_Bit = \'1\' or after it received a reference message."]
            #[inline(always)]
            pub fn wgtd(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<22,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Gap Finished Indicator\nSet when the CPU writes TTOCN.FGP, or by a time mark interrupt if TMG = \'1\', or via input pin\nm_ttcan_evt if TTOCN.GCS = \'1\'. Not set by Ref_Trigger_Gap or when Gap is finished by another\nnode sending a reference message.\n0= Reset at the end of each reference message\n1= Gap finished by M_TTCAN"]
            #[inline(always)]
            pub fn gfi(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<23,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Time Master Priority\n0x0-7 Priority of actual Time Master"]
            #[inline(always)]
            pub fn tmp(
                self,
            ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<24,0x7,1,0,u8,u8,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Gap Started Indicator\n0= No Gap in schedule, reset by each reference message and for all time slaves\n1= Gap time after Basic Cycle has started"]
            #[inline(always)]
            pub fn gsi(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<27,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Wait for Event\n0= No Gap announced, reset by a reference message with Next_is_Gap = \'0\'\n1= Reference message with Next_is_Gap = \'1\' received"]
            #[inline(always)]
            pub fn wfe(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<28,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Application Watchdog Event\nThe application watchdog is served by reading TTOST. When the watchdog is not served in time,\nbit AWE is set, all TTCAN communication is stopped, and the M_TTCAN is set into Bus Monitoring\nMode.\n0= Application Watchdog served in time\n1= Failed to serve Application Watchdog in time"]
            #[inline(always)]
            pub fn awe(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<29,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Wait for External Clock Synchronization\n0= No external clock synchronization pending\n1= Node waits for external clock synchronization to take effect. The bit is reset at the start of the\nnext basic cycle."]
            #[inline(always)]
            pub fn wecs(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<30,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Schedule Phase Lock\nThe bit is valid only when external synchronization is enabled (TTOCN.ESCN = \'1\'). In this case it\nsignals that the difference between cycle time configured by TTGTP.CTP and the cycle time at the\nrising edge at pin m_ttcan_evt is less or equal 9 NTU (see Section 4.11).\n0= Phase outside range\n1= Phase inside range"]
            #[inline(always)]
            pub fn spl(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ttost_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ttost_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttost {
            #[inline(always)]
            fn default() -> Ttost {
                <crate::RegValueT<Ttost_SPEC> as RegisterValue<_>>::new(128)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Turna_SPEC;
        impl crate::sealed::RegSpec for Turna_SPEC {
            type DataType = u32;
        }

        #[doc = "TUR Numerator Actual"]
        pub type Turna = crate::RegValueT<Turna_SPEC>;

        impl Turna {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn nav(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ffff,
                1,
                0,
                u32,
                u32,
                Turna_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ffff,
                    1,
                    0,
                    u32,
                    u32,
                    Turna_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Turna {
            #[inline(always)]
            fn default() -> Turna {
                <crate::RegValueT<Turna_SPEC> as RegisterValue<_>>::new(65536)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttlgt_SPEC;
        impl crate::sealed::RegSpec for Ttlgt_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Local & Global Time"]
        pub type Ttlgt = crate::RegValueT<Ttlgt_SPEC>;

        impl Ttlgt {
            #[doc = "Local Time\nNon-fractional part of local time, incremented once each local NTU (see Section 4.5).\n0x0000-FFFF Local time value of TTCAN node"]
            #[inline(always)]
            pub fn lt(
                self,
            ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ttlgt_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttlgt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Global Time\nNon-fractional part of the sum of the node\'s local time and its local offset (see Section 4.5).\n0x0000-FFFF Global time value of TTCAN network"]
            #[inline(always)]
            pub fn gt(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Ttlgt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttlgt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ttlgt {
            #[inline(always)]
            fn default() -> Ttlgt {
                <crate::RegValueT<Ttlgt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttctc_SPEC;
        impl crate::sealed::RegSpec for Ttctc_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Cycle Time & Count"]
        pub type Ttctc = crate::RegValueT<Ttctc_SPEC>;

        impl Ttctc {
            #[doc = "Cycle Time\nNon-fractional part of the difference of the node\'s local time and Ref_Mark (see Section 4.5).\n0x0000-FFFF Cycle time value of TTCAN Basic Cycle"]
            #[inline(always)]
            pub fn ct(
                self,
            ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ttctc_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttctc_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Cycle Count\n0x00-3F Number of actual Basic Cycle in the System Matrix"]
            #[inline(always)]
            pub fn cc(
                self,
            ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Ttctc_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x3f,1,0,u8,u8,Ttctc_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ttctc {
            #[inline(always)]
            fn default() -> Ttctc {
                <crate::RegValueT<Ttctc_SPEC> as RegisterValue<_>>::new(4128768)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttcpt_SPEC;
        impl crate::sealed::RegSpec for Ttcpt_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Capture Time"]
        pub type Ttcpt = crate::RegValueT<Ttcpt_SPEC>;

        impl Ttcpt {
            #[doc = "Cycle Count Value\nCycle count value captured together with SWV.\n0x00-3F Captured cycle count value"]
            #[inline(always)]
            pub fn ccv(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Ttcpt_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Ttcpt_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Stop Watch Value\nOn a rising/falling edge (as configured via TTOCN.SWP) at the Stop Watch Trigger pin m_ttcan_swt, when TTOCN.SWS is != \'00\' and TTIR.SWE is \'0\', the actual time value as selected\nby TTOCN.SWS (cycle, local, global) is copied to SWV and TTIR.SWE will be set to \'1\'. Capturing of the next stop watch value is enabled by resetting TTIR.SWE.\n0x0000-FFFF Captured Stop Watch value"]
            #[inline(always)]
            pub fn swv(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Ttcpt_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttcpt_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ttcpt {
            #[inline(always)]
            fn default() -> Ttcpt {
                <crate::RegValueT<Ttcpt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ttcsm_SPEC;
        impl crate::sealed::RegSpec for Ttcsm_SPEC {
            type DataType = u32;
        }

        #[doc = "TT Cycle Sync Mark"]
        pub type Ttcsm = crate::RegValueT<Ttcsm_SPEC>;

        impl Ttcsm {
            #[doc = "Cycle Sync Mark\nThe Cycle Sync Mark is measured"]
            #[inline(always)]
            pub fn csm(
                self,
            ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ttcsm_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    Ttcsm_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ttcsm {
            #[inline(always)]
            fn default() -> Ttcsm {
                <crate::RegValueT<Ttcsm_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}
