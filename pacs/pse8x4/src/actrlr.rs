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
#[doc = r"Autonomnous Controller"]
unsafe impl ::core::marker::Send for super::Actrlr {}
unsafe impl ::core::marker::Sync for super::Actrlr {}
impl super::Actrlr {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "control register"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<self::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "run command register"]
    #[inline(always)]
    pub const fn cmd_run(
        &self,
    ) -> &'static crate::common::Reg<self::CmdRun_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CmdRun_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "state override register"]
    #[inline(always)]
    pub const fn cmd_state(
        &self,
    ) -> &'static crate::common::Reg<self::CmdState_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CmdState_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "firmware trigger"]
    #[inline(always)]
    pub const fn fw_tr(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::FwTr_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10usize))
        }
    }

    #[doc = "status register"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "config register (only accessible if CTRL.EN=0)"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<self::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "pause debug register"]
    #[inline(always)]
    pub const fn debug_pause(
        &self,
    ) -> &'static crate::common::Reg<self::DebugPause_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DebugPause_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "single step debug register"]
    #[inline(always)]
    pub const fn debug_single_step(
        &self,
    ) -> &'static crate::common::Reg<self::DebugSingleStep_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DebugSingleStep_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "power status register"]
    #[inline(always)]
    pub const fn pwr_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Loop/Interval counter status register"]
    #[inline(always)]
    pub const fn cntr_status(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::CntrStatus_SPEC, crate::common::R>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x100usize))
        }
    }

    #[doc = "Timer Table Structure  (only accessible if CTRL.EN=0)"]
    #[inline(always)]
    pub fn ttcfg(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::actrlr::_Ttcfg, 64, 0x20> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl_SPEC;
impl crate::sealed::RegSpec for Ctrl_SPEC {
    type DataType = u32;
}

#[doc = "control register"]
pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

impl Ctrl {
    #[doc = "- 0: LPPASS IP disabled\n- 1: LPPASS IP enabled\n\nThis field functions as the Global Enable for the LPPASS IP.  This field must be set to gain read/write access to any other register in the LPPASS memory map.\n\nDuring initial IP release from reset (i.e. during POR), the LPPASS IP (along with its switched internal power domain) is disabled.\n\nAfter setting this bit, the LPPASS internal switched domain is powered up.  The user must then wait for PWR_STATUS.SW_OK to assert.  At this point, the user has read/write access to all LPPASS memory map registers.\n\nClearing this field (i.e. disabling the LPPASS) can lead to status only clearing, or status and configuration clearing (see CFG.DISABLE_MODE)."]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CmdRun_SPEC;
impl crate::sealed::RegSpec for CmdRun_SPEC {
    type DataType = u32;
}

#[doc = "run command register"]
pub type CmdRun = crate::RegValueT<CmdRun_SPEC>;

impl CmdRun {
    #[doc = "Autonomous Controller Run Command\n\nFirmware should only write to this field when STATUS=STOPPED or PAUSED.\n\nWhen firmware sets this field, the Autonomous Controller starts running at the State pointed to by CMD_STATE.  Hardware clears this field when the Autonomous Controller acknowledges the run command.  If this field is set while STATUS=RUNNING, the Autonomous Controller will not respond to the command (beyond clearing the field).\n\nThis register is reset whenever the following occurs:\n\n1.  The Autonomous Controller is disabled (clearing CTRL.ENABLED)\n2.  The LPPASS is configured for HS mode (STATUS.MODE=0) and the chip leaves an Active Mode."]
    #[inline(always)]
    pub fn run(self) -> crate::common::RegisterFieldBool<0, 1, 0, CmdRun_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, CmdRun_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for CmdRun {
    #[inline(always)]
    fn default() -> CmdRun {
        <crate::RegValueT<CmdRun_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CmdState_SPEC;
impl crate::sealed::RegSpec for CmdState_SPEC {
    type DataType = u32;
}

#[doc = "state override register"]
pub type CmdState = crate::RegValueT<CmdState_SPEC>;

impl CmdState {
    #[doc = "Autonomous Controller Command State \n\nThis field indicates where which AC State (0-63) the AC will execute instructions from when it receives a RUN or SINGLE_STEP command.  Hardware updates this field whenever the AC transitions from RUNNING to STOPPED or PAUSED.  When STOPPED or PAUSED, firmware can overrwrite this field to force the AC to execute from a specific STATE when triggered by a subsequent RUN or SINGLE_STEP command.  \n\nThis field must never be written to if STATUS=RUNNING.\n\nThis register is reset whenever the following occurs:\n\n1.  The Autonomous Controller is disabled (clearing CTRL.ENABLED)\n2.  The LPPASS is configured for HS mode (STATUS.MODE=0) and the chip leaves an Active Mode."]
    #[inline(always)]
    pub fn state(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, CmdState_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,CmdState_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CmdState {
    #[inline(always)]
    fn default() -> CmdState {
        <crate::RegValueT<CmdState_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FwTr_SPEC;
impl crate::sealed::RegSpec for FwTr_SPEC {
    type DataType = u32;
}

#[doc = "firmware trigger"]
pub type FwTr = crate::RegValueT<FwTr_SPEC>;

impl FwTr {
    #[doc = "Firmware Trigger \n\nThis field is used as a firmware trigger for the Autonomous Controller.  The Autonomous Controller can be programmed to respond to the firmware trigger by programming a state with a condtion (COND) TR_LPPASS_IN*.  Additionally, writing to this field will force the Autonomus Controller to wake from sleep. Hardware clears this bit when the Autonomous Controller acknowledges the trigger.\n\nThis register is reset whenever the following occurs:\n\n1.  The Autonomous Controller is disabled (clearing CTRL.ENABLED)\n2.  The LPPASS is configured for HS mode (STATUS.MODE=0) and the chip leaves an Active Mode."]
    #[inline(always)]
    pub fn fw_tr(self) -> crate::common::RegisterFieldBool<0, 1, 0, FwTr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, FwTr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for FwTr {
    #[inline(always)]
    fn default() -> FwTr {
        <crate::RegValueT<FwTr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "status register"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "This register indicates the current state of the Autonomous Controller (valid values are 0-63)."]
    #[inline(always)]
    pub fn cur_state(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Status_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Autonomous Controller status"]
    #[inline(always)]
    pub fn status(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x3,
        1,
        0,
        status::Status,
        status::Status,
        Status_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            8,
            0x3,
            1,
            0,
            status::Status,
            status::Status,
            Status_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "This field indicates the mode of the Autonomous Controller.  The Autonmous Controller always resets to HS mode.\n\nThis field is reset whenever the following occurs:\n\n1.  The Autonomous Controller is disabled (clearing CTRL.ENABLED)\n2.  The LPPASS is configured for HS mode (STATUS.MODE=0) and the chip leaves an Active Mode."]
    #[inline(always)]
    pub fn mode(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x1,
        1,
        0,
        status::Mode,
        status::Mode,
        Status_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x1,
            1,
            0,
            status::Mode,
            status::Mode,
            Status_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Status {
    #[inline(always)]
    fn default() -> Status {
        <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod status {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Status_SPEC;
    pub type Status = crate::EnumBitfieldStruct<u8, Status_SPEC>;
    impl Status {
        #[doc = "Autonomous Controller is stopped"]
        pub const STOPPED: Self = Self::new(0);

        #[doc = "Autonomous Controller is running"]
        pub const RUNNING: Self = Self::new(1);

        #[doc = "Autonomous Controller is paused"]
        pub const PAUSED: Self = Self::new(2);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mode_SPEC;
    pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
    impl Mode {
        #[doc = "Autonomous Controller is in High Speed (HS) mode\n\nIn this mode, the LPPASS IP is functional only in chip Active modes.  The LPPASS IP is clocked from a peripheral source derived from clk_hf."]
        pub const HS: Self = Self::new(0);

        #[doc = "Autonomous Controller is Low Power (LP) mode\n\nIn this mode, the LPPASS IP is functional in both chip Active and Deepsleep modes.  The LPPASS IP is clocked from the internal LPOSC."]
        pub const LP: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg_SPEC;
impl crate::sealed::RegSpec for Cfg_SPEC {
    type DataType = u32;
}

#[doc = "config register (only accessible if CTRL.EN=0)"]
pub type Cfg = crate::RegValueT<Cfg_SPEC>;

impl Cfg {
    #[doc = "DOUT output enable.  \n\nBits in this field must be set prior to writing to TIMER_TABLE_STRUCT.TT_CF0_DOUT.\n   \n-0 : DOUT\\[X\\] output disabled  \n- 1: DOUT\\[X\\] output enabled"]
    #[inline(always)]
    pub fn dout_en(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Autonomous Controller Sleep Mode\n\n-0 : Keep the LPPASS switched digital supply powered when the AC is sleeping  (i.e. AC state programmed to action (ACT)=WAIT_FOR,  and condition (COND)=wakeup source).  \n\n- 1: Power Down the LPPASS digital supply when AC is asleep (i.e. AC ACT=WAIT_FOR, AC_COND= wakeup source).  This has the following consequences to the LPPASS:\n     1.  Digital leakage is reduced (i.e. all logic on the LPPASS switched supply is powered off).\n     2.  CTBLs, SAR FIRs, and the DACs loose all configuration (i.e. they must be re-programmed to be functional again).\n     3.  The wakeup time is increased by 3us ( to account for the switched power domain coming up)."]
    #[inline(always)]
    pub fn sleep_mode(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Cfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Autonomous Controller Disable Mode\n\n-0 : Keep the LPPASS switched digital supply powered when the AC is disabled ( i.e. CTRL.ENABLED=0).  \n\n- 1: Power Down the LPPASS digital supply when AC is disabled.  This has the following consequences to the LPPASS:\n     1.  Digital leakage is reduced (i.e. all logic on the LPPASS switched supply is powered off).\n     2.  All LPPASS configuration is lost (all registers are reset and SRAMs lose data)."]
    #[inline(always)]
    pub fn disable_mode(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Cfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cfg {
    #[inline(always)]
    fn default() -> Cfg {
        <crate::RegValueT<Cfg_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DebugPause_SPEC;
impl crate::sealed::RegSpec for DebugPause_SPEC {
    type DataType = u32;
}

#[doc = "pause debug register"]
pub type DebugPause = crate::RegValueT<DebugPause_SPEC>;

impl DebugPause {
    #[doc = "Pause Command\n\nSetting this field requests the Autonomous Controller (AC) to pause.  \n\nThis field is used for debug purposes only.  \n\nThe AC waits for the present state to complete before pausing.  If the present state cannot complete (i.e. the ACT and COND are programmed improperly), the AC will not pause.  This command must not be used when executing an AC sleep state (ACT=WAIT_FOR and COND=WAKE_*).  \n\nWhen the AC is paused, all AC registerd conditions are cleared.\n\nHardware clears this bit when the Autonomous Controller is paused.  This command is ignored if STATUS.STATUS is PAUSED or STOP."]
    #[inline(always)]
    pub fn pause(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DebugPause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,DebugPause_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DebugPause {
    #[inline(always)]
    fn default() -> DebugPause {
        <crate::RegValueT<DebugPause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DebugSingleStep_SPEC;
impl crate::sealed::RegSpec for DebugSingleStep_SPEC {
    type DataType = u32;
}

#[doc = "single step debug register"]
pub type DebugSingleStep = crate::RegValueT<DebugSingleStep_SPEC>;

impl DebugSingleStep {
    #[doc = "Single Step Command\n\nSetting this field requests the Autonomous Controller (AC) to execute the next AC state (pointed to by CMD_STATE.STATE) and pause after completing that state.  \n\nThis field is used for debug purposes only.  \n\nIf the state (pointed to by CMD_STATE.STATE) cannot complete (i.e. the ACT and COND are programmed improperly), the AC will not pause at the end of the single step command.  This command must not be used when executing an AC sleep state (ACT=WAIT_FOR and COND=*_WAKE).  \n\nWhen the AC is paused, all AC registerd conditions are cleared.\n\nHardware clears this bit when the Autonomous Controller pauses after executing the single step command.  This command is ignored if STATUS.STATUS is RUNNING."]
    #[inline(always)]
    pub fn single_step(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DebugSingleStep_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,DebugSingleStep_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DebugSingleStep {
    #[inline(always)]
    fn default() -> DebugSingleStep {
        <crate::RegValueT<DebugSingleStep_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrStatus_SPEC;
impl crate::sealed::RegSpec for PwrStatus_SPEC {
    type DataType = u32;
}

#[doc = "power status register"]
pub type PwrStatus = crate::RegValueT<PwrStatus_SPEC>;

impl PwrStatus {
    #[doc = "This field indicates the status of the LPPASS switched power domain.  This status should be polled whenever CTRL.EN toggles from a 0 to 1.\n\n0: switched domain is powered off.\n1: switched domain is powered on."]
    #[inline(always)]
    pub fn sw_ok(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, PwrStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for PwrStatus {
    #[inline(always)]
    fn default() -> PwrStatus {
        <crate::RegValueT<PwrStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CntrStatus_SPEC;
impl crate::sealed::RegSpec for CntrStatus_SPEC {
    type DataType = u32;
}

#[doc = "Loop/Interval counter status register"]
pub type CntrStatus = crate::RegValueT<CntrStatus_SPEC>;

impl CntrStatus {
    #[doc = "This field indicates the assigned Autonomous Controller (AC) State of a counter.  Valid numbers are 0-63."]
    #[inline(always)]
    pub fn cur_state(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, CntrStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,CntrStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This field indicates the count value for the given counter."]
    #[inline(always)]
    pub fn cur_cnt(
        self,
    ) -> crate::common::RegisterField<8, 0xfff, 1, 0, u16, u16, CntrStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xfff,1,0,u16,u16,CntrStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This field indicates if the counter is busy (i.e. count value is non-zero)."]
    #[inline(always)]
    pub fn busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, CntrStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,CntrStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for CntrStatus {
    #[inline(always)]
    fn default() -> CntrStatus {
        <crate::RegValueT<CntrStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc = "Timer Table Structure  (only accessible if CTRL.EN=0)"]
#[non_exhaustive]
pub struct _Ttcfg;

#[doc = "Timer Table Structure  (only accessible if CTRL.EN=0)"]
pub type Ttcfg = &'static _Ttcfg;

unsafe impl ::core::marker::Sync for _Ttcfg {}
impl _Ttcfg {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "AC Table Configuration 0"]
    #[inline(always)]
    pub const fn tt_cfg0(
        &self,
    ) -> &'static crate::common::Reg<ttcfg::TtCfg0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ttcfg::TtCfg0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "AC Table Configuration 1"]
    #[inline(always)]
    pub const fn tt_cfg1(
        &self,
    ) -> &'static crate::common::Reg<ttcfg::TtCfg1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ttcfg::TtCfg1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "AC Table Configuration 2"]
    #[inline(always)]
    pub const fn tt_cfg2(
        &self,
    ) -> &'static crate::common::Reg<ttcfg::TtCfg2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ttcfg::TtCfg2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "AC Table Configuration 3"]
    #[inline(always)]
    pub const fn tt_cfg3(
        &self,
    ) -> &'static crate::common::Reg<ttcfg::TtCfg3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ttcfg::TtCfg3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "AC Table Configuration 4"]
    #[inline(always)]
    pub const fn tt_cfg4(
        &self,
    ) -> &'static crate::common::Reg<ttcfg::TtCfg4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ttcfg::TtCfg4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }
}

unsafe impl AsPtr for _Ttcfg {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ttcfg {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TtCfg0_SPEC;
    impl crate::sealed::RegSpec for TtCfg0_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Table Configuration 0"]
    pub type TtCfg0 = crate::RegValueT<TtCfg0_SPEC>;

    impl TtCfg0 {
        #[doc = "LPPASS data out generation (the corresponding bit in CFG.DOUT_EN must be set when using this field)\n\nThe data out bus is driven directly to the GPIO HSIO interface.  The HSIO interface must be programmed properly for the DOUT bus to be observed on the GPIO pins."]
        #[inline(always)]
        pub fn dout(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, TtCfg0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LPPASS Operating Mode\n0: High Speed (HS) Operation -  The PASS is clocked from CLK_HF directly (nominally 80MHz) and is only functional in chip Active mode (i.e. the IP is reset in chip Deepsleep and Hibernate)\n1: Low Power (LP) Operation - The PASS is clocked from CLK_LPOSC (4MHz) and is functional in chip Active and Deepsleep mode (i.e. the IP is only reset in Hibernate)"]
        #[inline(always)]
        pub fn mode(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mode Unlock\n0: Lock: MODE does NOT get updated\n1: Unlock: MODE does get updated"]
        #[inline(always)]
        pub fn mode_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PRB Unlock\n0: Lock: PRB fields: VREF1(0)_VAL, VREF1(0)_FW_MODE do NOT get updated\n1: Unlock: PRB fields: VREF1(0)_VAL, VREF1(0)_FW_MODE do get updated"]
        #[inline(always)]
        pub fn prb_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SAR Unlock\n0: Lock: SAR fields: EN does NOT get updated\n1: Unlock: SAR fields: EN does get updated"]
        #[inline(always)]
        pub fn sar_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC0 Unlock\n0: Lock: DAC0 fields: EN does NOT get updated\n1: Unlock: DAC0 fields: EN does get updated"]
        #[inline(always)]
        pub fn dac0_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See DAC0_UNLOCK"]
        #[inline(always)]
        pub fn dac1_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PTC Unlock\n0: Lock: PTC fields: CMP1(0)_EN, CMP1(0)_CFG do NOT get updated\n1: Unlock: PTC fields: CMP1(0)_EN, CMP1(0)_CFG do get updated"]
        #[inline(always)]
        pub fn ptc_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CTBL0 Unlock\n0: Lock: CTBL0 fields: OPA1(0)_EN, OPA1(0)_GAIN, OPA1(0)_CFG do NOT get updated\n1: Unlock: CTBL0 fields: OPA1(0)_EN, OPA1(0)_GAIN, OPA1(0)_CFG do get updated"]
        #[inline(always)]
        pub fn ctbl0_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See CTBL0_UNLOCK"]
        #[inline(always)]
        pub fn ctbl1_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DOUT Unlock\n0: Lock: DOUT does NOT get updated\n1: Unlock: DOUT does get updated"]
        #[inline(always)]
        pub fn dout_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, TtCfg0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TtCfg0 {
        #[inline(always)]
        fn default() -> TtCfg0 {
            <crate::RegValueT<TtCfg0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TtCfg1_SPEC;
    impl crate::sealed::RegSpec for TtCfg1_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Table Configuration 1"]
    pub type TtCfg1 = crate::RegValueT<TtCfg1_SPEC>;

    impl TtCfg1 {
        #[doc = "absolute address of the branch if taken (0-63 possible).\n\nThis field in only used if the AC action (ACT) is set to BRANCH_IF_* and the condtion (COND) is met."]
        #[inline(always)]
        pub fn br_addr(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, TtCfg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd_0(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, TtCfg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Autonomous Controller Condition"]
        #[inline(always)]
        pub fn cond(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3f,
            1,
            0,
            tt_cfg1::Cond,
            tt_cfg1::Cond,
            TtCfg1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3f,
                1,
                0,
                tt_cfg1::Cond,
                tt_cfg1::Cond,
                TtCfg1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd_1(
            self,
        ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, TtCfg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3,1,0,u8,u8,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Autonomous Controller Action"]
        #[inline(always)]
        pub fn action(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x7,
            1,
            0,
            tt_cfg1::Action,
            tt_cfg1::Action,
            TtCfg1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x7,
                1,
                0,
                tt_cfg1::Action,
                tt_cfg1::Action,
                TtCfg1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "AC Interrupt Set\n\nThis field is used for setting the Autonomous Controller Interrupt and/or trigger.  When set in a particular state, the AC generates a single cycle pulse to the interrupt logic.  The AC interrupt or AC trigger must be unmasked for this field to generate an interrupt/trigger.  \n\nIf ACTION=WAIT_FOR, the signle cycle pulse is generated after the COND occurs, otherwise the single cycle pulse is sent immediately upon entering the state where the field is set."]
        #[inline(always)]
        pub fn intr_set(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, TtCfg1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This field is used to set the timer/counter values for either interval and loop counts.  The actual count is CNT+1.  Therefore, the range is 1 to 4096.  The value of 1 is degenerate.\n\nThis field is only valid if the action (ACT) is set to WAIT_FOR, or BRANCH_IF_* and the condition (COND) is set to CNT_DONE.\n\nIf ACT is set to WAIT_FOR, the counter is first loaded with CNT+1 and is subsequently decremented every clock cycle (clock set by MODE).  On terminal count, the CNT_DONE trigger is asserted.\n\nIf ACT is set to BRANCH_IF_*, the counter is first checked if it is busy (count value is nonzero).  If busy, the counter is decremented.  If not busy, the counter is loaded with CNT+1.  On terminal count, the CNT_DONE trigger is asserted."]
        #[inline(always)]
        pub fn cnt(
            self,
        ) -> crate::common::RegisterField<20, 0xfff, 1, 0, u16, u16, TtCfg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xfff,1,0,u16,u16,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TtCfg1 {
        #[inline(always)]
        fn default() -> TtCfg1 {
            <crate::RegValueT<TtCfg1_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod tt_cfg1 {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Cond_SPEC;
        pub type Cond = crate::EnumBitfieldStruct<u8, Cond_SPEC>;
        impl Cond {
            #[doc = "Hardcoded FALSE value"]
            pub const FALSE: Self = Self::new(0);

            #[doc = "Hardcoded TRUE value"]
            pub const TRUE: Self = Self::new(1);

            #[doc = "Enabled block(s) are ready for use."]
            pub const BLOCK_READY: Self = Self::new(2);

            #[doc = "if the ACTION is WAIT_FOR - this is an interval timer.  \nIf the ACTION is BRANCH IF - this is a loop counter."]
            pub const CNT_DONE: Self = Self::new(3);

            #[doc = "SAR Sequencer Done"]
            pub const SAR_DONE: Self = Self::new(4);

            #[doc = "SAR Sequencer EOS"]
            pub const SAR_EOS: Self = Self::new(5);

            #[doc = "SAR Range 0 detection"]
            pub const SAR_RANGE_0: Self = Self::new(6);

            #[doc = "SAR Range 1 detection"]
            pub const SAR_RANGE_1: Self = Self::new(7);

            #[doc = "SAR Range 2 detection"]
            pub const SAR_RANGE_2: Self = Self::new(8);

            #[doc = "SAR Range 3 detection"]
            pub const SAR_RANGE_3: Self = Self::new(9);

            #[doc = "SAR BUSY detection\n\nThis status is set whenever the SAR is running a scan.  This status is transparent from the SAR sequencer (i.e. the status is not sticky)."]
            pub const SAR_BUSY: Self = Self::new(10);

            #[doc = "SAR FIR0 Done detection"]
            pub const SAR_FIR_0_DONE: Self = Self::new(11);

            #[doc = "SAR FIR1 Done detection"]
            pub const SAR_FIR_1_DONE: Self = Self::new(12);

            #[doc = "SAR FIFO Done"]
            pub const SAR_FIFO_DONE: Self = Self::new(13);

            #[doc = "SAR FIR0 FIFO Done detection"]
            pub const SAR_FIR_0_FIFO_DONE: Self = Self::new(14);

            #[doc = "SAR FIR1 FIFO Done detection"]
            pub const SAR_FIR_1_FIFO_DONE: Self = Self::new(15);

            #[doc = "PTC Post Processor 0 Strobe"]
            pub const PTC_STROBE_0: Self = Self::new(16);

            #[doc = "PTC Post Processor 1 Strobe"]
            pub const PTC_STROBE_1: Self = Self::new(17);

            #[doc = "PTC COMP0 output"]
            pub const PTC_CMP_0: Self = Self::new(18);

            #[doc = "PTC COMP1 output"]
            pub const PTC_CMP_1: Self = Self::new(19);

            #[doc = "PTC Post Processor 0 Range output"]
            pub const PTC_RANGE_0: Self = Self::new(20);

            #[doc = "PTC Post Processor 1 Range output"]
            pub const PTC_RANGE_1: Self = Self::new(21);

            #[doc = "CTBL0 COMP0 output"]
            pub const CTBL_0_CMP_0: Self = Self::new(22);

            #[doc = "CTBL0 COMP1 output"]
            pub const CTBL_0_CMP_1: Self = Self::new(23);

            #[doc = "CTBL1 COMP0 output"]
            pub const CTBL_1_CMP_0: Self = Self::new(24);

            #[doc = "CTBL1 COMP1 output"]
            pub const CTBL_1_CMP_1: Self = Self::new(25);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(26);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(27);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(28);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(29);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(30);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(31);

            #[doc = "Chip Active Mode Status\n\nThis status is set whenever the system is operating in Active Mode (this includes all Low Power active modes)"]
            pub const CHIP_ACTIVE_MODE: Self = Self::new(32);

            #[doc = "Chip Deepsleep Mode Status\n\nThis status is set whenever the system is operating in Deepsleep Mode (this includes all RAM power modes in Deepsleep)"]
            pub const CHIP_DEEPSLEEP_MODE: Self = Self::new(33);

            #[doc = "External trigger 0 (or the FW trigger 0)"]
            pub const TR_LPPASS_IN_0: Self = Self::new(34);

            #[doc = "External trigger 0 (or the FW trigger 1)"]
            pub const TR_LPPASS_IN_1: Self = Self::new(35);

            #[doc = "External trigger 0 (or the FW trigger 2)"]
            pub const TR_LPPASS_IN_2: Self = Self::new(36);

            #[doc = "External trigger 0 (or the FW trigger 3)"]
            pub const TR_LPPASS_IN_3: Self = Self::new(37);

            #[doc = "External Trigger Wakeup Source"]
            pub const TR_LPPASS_IN_WAKE: Self = Self::new(38);

            #[doc = "Timer Wakeup Source"]
            pub const TIMER_DONE_WAKE: Self = Self::new(39);

            #[doc = "CTBL0 comparator 0 wakeup"]
            pub const CTBL_0_CMP_0_WAKE: Self = Self::new(40);

            #[doc = "CTBL0 comparator 1 wakeup"]
            pub const CTBL_0_CMP_1_WAKE: Self = Self::new(41);

            #[doc = "CTBL1 comparator 0 wakeup"]
            pub const CTBL_1_CMP_0_WAKE: Self = Self::new(42);

            #[doc = "CTBL1 comparator 1 wakeup"]
            pub const CTBL_1_CMP_1_WAKE: Self = Self::new(43);

            #[doc = "PTC comparator 0 wakeup"]
            pub const PTC_CMP_0_WAKE: Self = Self::new(44);

            #[doc = "PTC comparator 1 wakeup"]
            pub const PTC_CMP_1_WAKE: Self = Self::new(45);

            #[doc = "FIFO Level 0 trigger\n\nThis status is set whenever FIFO0 level condition has been met (FIFO_LEVEL0.LEVEL).  This status is transparent from the FIFO (i.e. the status is not sticky)."]
            pub const FIFO_LEVEL_0: Self = Self::new(46);

            #[doc = "FIFO Level 1 trigger"]
            pub const FIFO_LEVEL_1: Self = Self::new(47);

            #[doc = "FIFO Level 2 trigger"]
            pub const FIFO_LEVEL_2: Self = Self::new(48);

            #[doc = "FIFO Level 3 trigger"]
            pub const FIFO_LEVEL_3: Self = Self::new(49);

            #[doc = "FIFO Level 4 trigger"]
            pub const FIFO_LEVEL_4: Self = Self::new(50);

            #[doc = "FIFO Level 5 trigger"]
            pub const FIFO_LEVEL_5: Self = Self::new(51);

            #[doc = "FIFO Level 6 trigger"]
            pub const FIFO_LEVEL_6: Self = Self::new(52);

            #[doc = "FIFO Level 7 trigger"]
            pub const FIFO_LEVEL_7: Self = Self::new(53);

            #[doc = "DAC0 Range 0 detection"]
            pub const DAC_0_RANGE_0: Self = Self::new(54);

            #[doc = "DAC0 Range 1 detection"]
            pub const DAC_0_RANGE_1: Self = Self::new(55);

            #[doc = "DAC0 Range 2 detection"]
            pub const DAC_0_RANGE_2: Self = Self::new(56);

            #[doc = "DAC0 End of Waveform event"]
            pub const DAC_0_EPOCH: Self = Self::new(57);

            #[doc = "DAC0 Strobe"]
            pub const DAC_0_STROBE: Self = Self::new(58);

            #[doc = "DAC1 Range 0 detection"]
            pub const DAC_1_RANGE_0: Self = Self::new(59);

            #[doc = "DAC1 Range 1 detection"]
            pub const DAC_1_RANGE_1: Self = Self::new(60);

            #[doc = "DAC1 Range 2 detection"]
            pub const DAC_1_RANGE_2: Self = Self::new(61);

            #[doc = "DAC1 End of Waveform event"]
            pub const DAC_1_EPOCH: Self = Self::new(62);

            #[doc = "DAC1 Strobe"]
            pub const DAC_1_STROBE: Self = Self::new(63);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Action_SPEC;
        pub type Action = crate::EnumBitfieldStruct<u8, Action_SPEC>;
        impl Action {
            #[doc = "Stop the autonomous controller"]
            pub const STOP: Self = Self::new(0);

            #[doc = "Proceed to the next state"]
            pub const NEXT: Self = Self::new(1);

            #[doc = "Wait for the associated COND to occur before moving to the next state \n\nIf COND=FALSE, stay in the present state indefinitely.  If COND=TRUE, move to the next state."]
            pub const WAIT_FOR: Self = Self::new(2);

            #[doc = "Check if COND has occurred, If it has, take the indicated branch (BR ADDR), if not, proceed to the next state.  \n\nIf COND=FALSE, proceed to the next state.  If COND=TRUE, take the indicated branch (BR_ADDR)."]
            pub const BRANCH_IF_TRUE: Self = Self::new(3);

            #[doc = "Check if COND has occurred, If it has proceed to the next state, if not, take the indicated branch (BR ADDR)\n\nIf COND=FALSE,  take the indicated branch (BR_ADDR).  If COND=TRUE, proceed to the next state."]
            pub const BRANCH_IF_FALSE: Self = Self::new(4);

            #[doc = "Check if COND has occurred, If it has, take the indicated branch (BR ADDR), if not, proceed to the next state."]
            pub const BRANCH_IF_TRUE_CLR: Self = Self::new(5);

            #[doc = "Check if COND has occurred, If it has proceed to the next state, if not, take the indicated branch (BR ADDR)"]
            pub const BRANCH_IF_FALSE_CLR: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(7);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TtCfg2_SPEC;
    impl crate::sealed::RegSpec for TtCfg2_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Table Configuration 2"]
    pub type TtCfg2 = crate::RegValueT<TtCfg2_SPEC>;

    impl TtCfg2 {
        #[doc = "CTBL0 Opamp0 gain control.\n\nThis field affects the value of the input (Rin) and feedback (Rfb) resistors.\n\nThis field is only used by the Autonomous Controller if CTBL0_UNLOCK is set.  Otherwise, the field is ignored.\n\nThis field is only valid if CTBL0_STA_CFG_Regs.CFG.OA0_TOPO= 1 (PGA), 2 (TIA), 4 (Differential Amplifier)\n\nFor PGA and Differential Amplifier configuration, both input and feedback resistors are used.\nFor TIA configuration, only the feedback resistor is used.\n\nFor Differential Amplifier configurations, CTBL0_OA0_GAIN must equal CTBL0_OA1_GAIN"]
        #[inline(always)]
        pub fn ctbl0_oa0_gain(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            tt_cfg2::Ctbl0Oa0Gain,
            tt_cfg2::Ctbl0Oa0Gain,
            TtCfg2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                tt_cfg2::Ctbl0Oa0Gain,
                tt_cfg2::Ctbl0Oa0Gain,
                TtCfg2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "CTBL0 Opamp0 Mux Configuration\n\nThis field determines the state of all input and reference muxes to the Opamp along with the output driver (i.e. if the oamp drives internal loads only or internal/external loads).\n\nThis field is only used by the Autonomous Controller if CTBL0_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn ctbl0_oa0_cfg(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x7,
            1,
            0,
            tt_cfg2::Ctbl0Oa0Cfg,
            tt_cfg2::Ctbl0Oa0Cfg,
            TtCfg2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x7,
                1,
                0,
                tt_cfg2::Ctbl0Oa0Cfg,
                tt_cfg2::Ctbl0Oa0Cfg,
                TtCfg2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "CTBL0 Opamp0 enable\n\nThis field is only used by the Autonomous Controller if CTBL0_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn ctbl0_oa0_en(
            self,
        ) -> crate::common::RegisterField<
            7,
            0x1,
            1,
            0,
            tt_cfg2::Ctbl0Oa0En,
            tt_cfg2::Ctbl0Oa0En,
            TtCfg2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                7,
                0x1,
                1,
                0,
                tt_cfg2::Ctbl0Oa0En,
                tt_cfg2::Ctbl0Oa0En,
                TtCfg2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "CTBL0 Opamp1 gain control.\n\nThis field affects the value of the input (Rin) and feedback (Rfb) resistors.\n\nThis field is only used by the Autonomous Controller if CTBL0_UNLOCK is set.  Otherwise, the field is ignored.\n\nThis field is only valid if CTBL0_STA_CFG_Regs.CFG.OA1_TOPO= 1 (PGA), 2 (TIA), 4 (Differential Amplifier)\n\nFor PGA and Differential Amplifier configuration, both input and feedback resistors are used.\nFor TIA configuration, only the feedback resistor is used.\n\nFor Differential Amplifier configurations, CTBL0_OA0_GAIN must equal CTBL0_OA1_GAIN"]
        #[inline(always)]
        pub fn ctbl0_oa1_gain(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            tt_cfg2::Ctbl0Oa1Gain,
            tt_cfg2::Ctbl0Oa1Gain,
            TtCfg2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                tt_cfg2::Ctbl0Oa1Gain,
                tt_cfg2::Ctbl0Oa1Gain,
                TtCfg2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "CTBL0 Opamp1 Mux Configuration\n\nThis field determines the state of all input and reference muxes to the Opamp along with the output driver (i.e. if the oamp drives internal loads only or internal/external loads).\n\nThis field is only used by the Autonomous Controller if CTBL0_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn ctbl0_oa1_cfg(
            self,
        ) -> crate::common::RegisterField<
            12,
            0x7,
            1,
            0,
            tt_cfg2::Ctbl0Oa1Cfg,
            tt_cfg2::Ctbl0Oa1Cfg,
            TtCfg2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0x7,
                1,
                0,
                tt_cfg2::Ctbl0Oa1Cfg,
                tt_cfg2::Ctbl0Oa1Cfg,
                TtCfg2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See CTBL0_OA0_EN"]
        #[inline(always)]
        pub fn ctbl0_oa1_en(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, TtCfg2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See CTBL0_OA0_GAIN"]
        #[inline(always)]
        pub fn ctbl1_oa0_gain(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, TtCfg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See CTBL0_OA0_CFG"]
        #[inline(always)]
        pub fn ctbl1_oa0_cfg(
            self,
        ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, TtCfg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x7,1,0,u8,u8,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See CTBL0_OA0_EN"]
        #[inline(always)]
        pub fn ctbl1_oa0_en(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, TtCfg2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<23,1,0,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See CTBL0_OA0_GAIN"]
        #[inline(always)]
        pub fn ctbl1_oa1_gain(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, TtCfg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See CTBL0_OA0_CFG"]
        #[inline(always)]
        pub fn ctbl1_oa1_cfg(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, TtCfg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CTBL1 Opamp1 enable\n\nThis field is only used by the Autonomous Controller if CTBL1_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn ctbl1_oa1_en(
            self,
        ) -> crate::common::RegisterField<
            31,
            0x1,
            1,
            0,
            tt_cfg2::Ctbl1Oa1En,
            tt_cfg2::Ctbl1Oa1En,
            TtCfg2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                31,
                0x1,
                1,
                0,
                tt_cfg2::Ctbl1Oa1En,
                tt_cfg2::Ctbl1Oa1En,
                TtCfg2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TtCfg2 {
        #[inline(always)]
        fn default() -> TtCfg2 {
            <crate::RegValueT<TtCfg2_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod tt_cfg2 {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Ctbl0Oa0Gain_SPEC;
        pub type Ctbl0Oa0Gain = crate::EnumBitfieldStruct<u8, Ctbl0Oa0Gain_SPEC>;
        impl Ctbl0Oa0Gain {
            #[doc = "Rin = 192k, Rfb = 0\nGain of 1.00"]
            pub const _1_00: Self = Self::new(0);

            #[doc = "Rin = 135k, Rfb = 57k\nNon-Inverting PGA: Gain of 1.42\nInverting PGA: Gain of 0.42..."]
            pub const _1_42: Self = Self::new(1);

            #[doc = "Rin = 96k, Rfb = 96k\nNon-Inverting PGA: Gain of 2.00\nInverting PGA: Gain of 1.00..."]
            pub const _2_00: Self = Self::new(2);

            #[doc = "Rin = 69k, Rfb = 123k\nNon-Inverting PGA: Gain of 2.78\nInverting PGA: Gain of 1.78..."]
            pub const _2_78: Self = Self::new(3);

            #[doc = "Rin = 48k, Rfb = 144k\nNon-Inverting PGA: Gain of 4.00\nInverting PGA: Gain of 3.00..."]
            pub const _4_00: Self = Self::new(4);

            #[doc = "Rin = 33k, Rfb = 159k\nNon-Inverting PGA: Gain of 5.82\nInverting PGA: Gain of 4.82..."]
            pub const _5_82: Self = Self::new(5);

            #[doc = "Rin = 24k, Rfb = 168k\nNon-Inverting PGA: Gain of 8.00\nInverting PGA: Gain of 7.00..."]
            pub const _8_00: Self = Self::new(6);

            #[doc = "Rin = 18k, Rfb = 174k\nNon-Inverting PGA: Gain of 10.67\nInverting PGA: Gain of 9.67..."]
            pub const _10_67: Self = Self::new(7);

            #[doc = "Rin = 12k, Rfb = 180k\nNon-Inverting PGA: Gain of 16.00\nInverting PGA: Gain of 15.00..."]
            pub const _16_00: Self = Self::new(8);

            #[doc = "Rin = 9k, Rfb = 183k\nNon-Inverting PGA: Gain of 21.33\nInverting PGA: Gain of 20.33..."]
            pub const _21_33: Self = Self::new(9);

            #[doc = "Rin = 6k, Rfb = 186k\nNon-Inverting PGA: Gain of 32.00\nInverting PGA: Gain of 31.00..."]
            pub const _32_00: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Ctbl0Oa0Cfg_SPEC;
        pub type Ctbl0Oa0Cfg = crate::EnumBitfieldStruct<u8, Ctbl0Oa0Cfg_SPEC>;
        impl Ctbl0Oa0Cfg {
            #[doc = "Configuration 0 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs0"]
            pub const CFG_0: Self = Self::new(0);

            #[doc = "Configuration 1 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs1"]
            pub const CFG_1: Self = Self::new(1);

            #[doc = "Configuration 2 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs2"]
            pub const CFG_2: Self = Self::new(2);

            #[doc = "Configuration 3 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs3"]
            pub const CFG_3: Self = Self::new(3);

            #[doc = "Configuration 4 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs4"]
            pub const CFG_4: Self = Self::new(4);

            #[doc = "Configuration 5 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs5"]
            pub const CFG_5: Self = Self::new(5);

            #[doc = "Configuration 6 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs6"]
            pub const CFG_6: Self = Self::new(6);

            #[doc = "Configuration 7 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs7"]
            pub const CFG_7: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Ctbl0Oa0En_SPEC;
        pub type Ctbl0Oa0En = crate::EnumBitfieldStruct<u8, Ctbl0Oa0En_SPEC>;
        impl Ctbl0Oa0En {
            #[doc = "Disabled\n\nCTBL0 Opamp0 is powered down, comparator logic is reset and all CTBL0 OA0 AC conditions are cleared.  CTBL0 configuration is retained."]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Enabled\n\nCTBL0 Opamp0 is powered and all logic is enabled and clocked."]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Ctbl0Oa1Gain_SPEC;
        pub type Ctbl0Oa1Gain = crate::EnumBitfieldStruct<u8, Ctbl0Oa1Gain_SPEC>;
        impl Ctbl0Oa1Gain {
            #[doc = "Rin = 192k, Rfb = 0\nGain of 1.00"]
            pub const _1_00: Self = Self::new(0);

            #[doc = "Rin = 135k, Rfb = 57k\nNon-Inverting PGA: Gain of 1.42\nInverting PGA: Gain of 0.42..."]
            pub const _1_42: Self = Self::new(1);

            #[doc = "Rin = 96k, Rfb = 96k\nNon-Inverting PGA: Gain of 2.00\nInverting PGA: Gain of 1.00..."]
            pub const _2_00: Self = Self::new(2);

            #[doc = "Rin = 69k, Rfb = 123k\nNon-Inverting PGA: Gain of 2.78\nInverting PGA: Gain of 1.78..."]
            pub const _2_78: Self = Self::new(3);

            #[doc = "Rin = 48k, Rfb = 144k\nNon-Inverting PGA: Gain of 4.00\nInverting PGA: Gain of 3.00..."]
            pub const _4_00: Self = Self::new(4);

            #[doc = "Rin = 33k, Rfb = 159k\nNon-Inverting PGA: Gain of 5.82\nInverting PGA: Gain of 4.82..."]
            pub const _5_82: Self = Self::new(5);

            #[doc = "Rin = 24k, Rfb = 168k\nNon-Inverting PGA: Gain of 8.00\nInverting PGA: Gain of 7.00..."]
            pub const _8_00: Self = Self::new(6);

            #[doc = "Rin = 18k, Rfb = 174k\nNon-Inverting PGA: Gain of 10.67\nInverting PGA: Gain of 9.67..."]
            pub const _10_67: Self = Self::new(7);

            #[doc = "Rin = 12k, Rfb = 180k\nNon-Inverting PGA: Gain of 16.00\nInverting PGA: Gain of 15.00..."]
            pub const _16_00: Self = Self::new(8);

            #[doc = "Rin = 9k, Rfb = 183k\nNon-Inverting PGA: Gain of 21.33\nInverting PGA: Gain of 20.33..."]
            pub const _21_33: Self = Self::new(9);

            #[doc = "Rin = 6k, Rfb = 186k\nNon-Inverting PGA: Gain of 32.00\nInverting PGA: Gain of 31.00..."]
            pub const _32_00: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Ctbl0Oa1Cfg_SPEC;
        pub type Ctbl0Oa1Cfg = crate::EnumBitfieldStruct<u8, Ctbl0Oa1Cfg_SPEC>;
        impl Ctbl0Oa1Cfg {
            #[doc = "Configuration 0 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs0"]
            pub const CFG_0: Self = Self::new(0);

            #[doc = "Configuration 1 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs1"]
            pub const CFG_1: Self = Self::new(1);

            #[doc = "Configuration 2 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs2"]
            pub const CFG_2: Self = Self::new(2);

            #[doc = "Configuration 3 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs3"]
            pub const CFG_3: Self = Self::new(3);

            #[doc = "Configuration 4 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs4"]
            pub const CFG_4: Self = Self::new(4);

            #[doc = "Configuration 5 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs5"]
            pub const CFG_5: Self = Self::new(5);

            #[doc = "Configuration 6 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs6"]
            pub const CFG_6: Self = Self::new(6);

            #[doc = "Configuration 7 \n\nMux settings determined by CTBL0_DYN_CFG_STRUCT_Regs7"]
            pub const CFG_7: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Ctbl1Oa1En_SPEC;
        pub type Ctbl1Oa1En = crate::EnumBitfieldStruct<u8, Ctbl1Oa1En_SPEC>;
        impl Ctbl1Oa1En {
            #[doc = "Disabled\n\nCTBL1 Opamp1 is powered down, comparator logic is reset and all CTBL1 OA1 AC conditions are cleared.  CTBL1 configuration is retained."]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Enabled\n\nCTBL1 Opamp1 is powered and all logic is enabled and clocked."]
            pub const ENABLED: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TtCfg3_SPEC;
    impl crate::sealed::RegSpec for TtCfg3_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Table Configuration 3"]
    pub type TtCfg3 = crate::RegValueT<TtCfg3_SPEC>;

    impl TtCfg3 {
        #[doc = "SAR Timer Table Entry State\n\nThis field is a pointer to the entry address of the SAR sequencer state table.\n\nIf ACTRLR.STATUS.MODE=0, this field points to the High Speed state table (SEQ.HS.DATA)\nIf ACTRLR.STATUS.MODE=1, this field points to the Low Power state table (SEQ.LP.DATA)\n\nValid values are 0-31.\n\nThis field is ignored unless the following conditions are guaranteed:\n\n1.  The SAR is triggered (SAR_TR=1).\n2.  The SAR has been enabled in a prior state (SAR_EN=1) and is ready (i.e. the AC has waited for BLOCK_READY in the same state where the SAR was enabled).\n3.  The SAR is idle (SAR.SAR_STA_CFG.STATUS.BUSY=0).\n\nThis field is pointer to the entry address of the SAR sequencer state table.\n\nIf ACTRLR.STATUS.MODE=0, this field points to the High Speed state table (SEQ.HS.DATA)\nIf ACTRLR.STATUS.MODE=1, this field points to the Low Power state table (SEQ.LP.DATA)"]
        #[inline(always)]
        pub fn sar_entry_addr(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd_2(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SAR Trigger (initiate SAR operation at sequencer address pointed to by SAR_ENTRY_ADDR)\n\nWhen entering a state where this field is set, the AC generates a single cycle pulse (trigger) to the SAR sequencer. This trigger is ignored by the SAR sequencer unless ALL of the following conditions are guaranteed:\n\n1.  The SAR has been enabled in a prior state (SAR_EN=1) and is ready (i.e. the AC has waited for BLOCK_READY in the same state where the SAR was enabled).\n2.  The SAR is idle (SAR.SAR_STA_CFG.STATUS.BUSY=0)."]
        #[inline(always)]
        pub fn sar_tr(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SAR enable\n\nThis field is only used by the Autonomous Controller if SAR_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn sar_en(
            self,
        ) -> crate::common::RegisterField<
            7,
            0x1,
            1,
            0,
            tt_cfg3::SarEn,
            tt_cfg3::SarEn,
            TtCfg3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                7,
                0x1,
                1,
                0,
                tt_cfg3::SarEn,
                tt_cfg3::SarEn,
                TtCfg3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC0 Channel select\n\nThis field is pointer to the active DAC channel.  Valid values are 0-15.\n\nThis field is ignored unless the following conditions are guaranteed:\n\n1.  The DAC is triggered (DAC0_TR=1).\n2.  The DAC has been enabled in a prior state (DAC0_EN=1) and is ready (i.e. the AC has waited for BLOCK_READY in the same state where DAC0 was enabled)."]
        #[inline(always)]
        pub fn dac0_channel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            tt_cfg3::Dac0Channel,
            tt_cfg3::Dac0Channel,
            TtCfg3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                tt_cfg3::Dac0Channel,
                tt_cfg3::Dac0Channel,
                TtCfg3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC0 Trigger\n\nThis field initiates DAC operation per the DAC0_CHANNEL selection.  When entering a state where this field is set, the AC generates a single cycle pulse (trigger) to the DAC0 logic.\n\nThis field is ignored unless: the DAC has been enabled in a prior state (DAC0_EN=1) and is ready (i.e. the AC has waited for BLOCK_READY in the same state where DAC0 was enabled).\n\nThe DAC does NOT need to be disabled when switching channels."]
        #[inline(always)]
        pub fn dac0_tr(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC0 Increment\n\nWhen entering a state where this field is set, the AC generates a single cycle pulse (increment) to the DAC0 logic.\n\nDAC_INC and DAC_DEC CANNOT be simultaneously set in a given state (doing so will cause DAC_DEC to be ignored by the DAC0 logic).\n\nThis field is only used by the DAC0 logic if the DAC0_CHANNEL field is set to 0-14 (Hardware channels) and DAC0.DAC_STA_CFG.CHAN_CFG.MODE = ADDR or DATA.\n\nIf DAC0.DAC_STA_CFG.CHAN_CFG.MODE=ADDR, the DAC0 logic increments the DAC address (Amount set by DAC0.DAC_STA_CFG.CHAN_CFG.STEP_SIZE_EN and STEP_SIZE_SEL)\n\nIf DAC0.DAC_STA_CFG.CHAN_CFG.MODE=DATA, the DAC0 logic increments the DAC Value (Amount set by CHAN_CFG.STEP_SIZE_EN and STEP_SIZE_SEL)"]
        #[inline(always)]
        pub fn dac0_inc(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC0 Decrement\n\nWhen entering a state where this field is set, the AC generates a single cycle pulse (decrement) to the DAC0 logic.\n\nDAC_INC and DAC_DEC CANNOT be simultaneously set in a given state (doing so will cause DAC_DEC to be ignored by the DAC0 logic).\n\nThis field is only used by the DAC0 logic if the DAC0_CHANNEL field is set to 0-14 (Hardware channels) and DAC0.DAC_STA_CFG.CHAN_CFG.MODE = ADDR or DATA.\n\nIf DAC0.DAC_STA_CFG.CHAN_CFG.MODE=ADDR, the DAC0 logic decrements the DAC address (Amount set by DAC0.DAC_STA_CFG.CHAN_CFG.STEP_SIZE_EN and STEP_SIZE_SEL)\n\nIf DAC0.DAC_STA_CFG.CHAN_CFG.MODE=DATA, the DAC0 logic decrements the DAC Value (Amount set by CHAN_CFG.STEP_SIZE_EN and STEP_SIZE_SEL)"]
        #[inline(always)]
        pub fn dac0_dec(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC0 enable\n\nThis field is only used by the Autonomous Controller if DAC0_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn dac0_en(
            self,
        ) -> crate::common::RegisterField<
            15,
            0x1,
            1,
            0,
            tt_cfg3::Dac0En,
            tt_cfg3::Dac0En,
            TtCfg3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                15,
                0x1,
                1,
                0,
                tt_cfg3::Dac0En,
                tt_cfg3::Dac0En,
                TtCfg3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See DAC0_CHANNEL"]
        #[inline(always)]
        pub fn dac1_channel(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See DAC0_TR"]
        #[inline(always)]
        pub fn dac1_tr(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See DAC0_INC"]
        #[inline(always)]
        pub fn dac1_inc(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<21,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See DAC0_DEC"]
        #[inline(always)]
        pub fn dac1_dec(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<22,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See DAC0_EN"]
        #[inline(always)]
        pub fn dac1_en(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<23,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PTC Comp0 Mux Configuration\n\nThis field determines the state of all input muxes to the Comparator 0.\n\nThis field is only used by the Autonomous Controller if PTC_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn ptc_cmp0_cfg(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            tt_cfg3::PtcCmp0Cfg,
            tt_cfg3::PtcCmp0Cfg,
            TtCfg3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                tt_cfg3::PtcCmp0Cfg,
                tt_cfg3::PtcCmp0Cfg,
                TtCfg3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "PTC Comparator0 enable\n\nThis field is only used by the Autonomous Controller if PTC_UNLOCK is set.  Otherwise, the field is ignored."]
        #[inline(always)]
        pub fn ptc_cmp0_en(
            self,
        ) -> crate::common::RegisterField<
            27,
            0x1,
            1,
            0,
            tt_cfg3::PtcCmp0En,
            tt_cfg3::PtcCmp0En,
            TtCfg3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                27,
                0x1,
                1,
                0,
                tt_cfg3::PtcCmp0En,
                tt_cfg3::PtcCmp0En,
                TtCfg3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See PTC_CMP0_CFG"]
        #[inline(always)]
        pub fn ptc_cmp1_cfg(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See PTC_CMP0_EN"]
        #[inline(always)]
        pub fn ptc_cmp1_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, TtCfg3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TtCfg3 {
        #[inline(always)]
        fn default() -> TtCfg3 {
            <crate::RegValueT<TtCfg3_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod tt_cfg3 {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct SarEn_SPEC;
        pub type SarEn = crate::EnumBitfieldStruct<u8, SarEn_SPEC>;
        impl SarEn {
            #[doc = "Disabled"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Enabled\n\nSAR is powered and all SAR (FIR) logic is enabled and clocked."]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Dac0Channel_SPEC;
        pub type Dac0Channel = crate::EnumBitfieldStruct<u8, Dac0Channel_SPEC>;
        impl Dac0Channel {
            #[doc = "Channel 0"]
            pub const CHANNEL_0: Self = Self::new(0);

            #[doc = "Channel 1"]
            pub const CHANNEL_1: Self = Self::new(1);

            #[doc = "Channel 2"]
            pub const CHANNEL_2: Self = Self::new(2);

            #[doc = "Channel 3"]
            pub const CHANNEL_3: Self = Self::new(3);

            #[doc = "Channel 4"]
            pub const CHANNEL_4: Self = Self::new(4);

            #[doc = "Channel 5"]
            pub const CHANNEL_5: Self = Self::new(5);

            #[doc = "Channel 6"]
            pub const CHANNEL_6: Self = Self::new(6);

            #[doc = "Channel 7"]
            pub const CHANNEL_7: Self = Self::new(7);

            #[doc = "Channel 8"]
            pub const CHANNEL_8: Self = Self::new(8);

            #[doc = "Channel 9"]
            pub const CHANNEL_9: Self = Self::new(9);

            #[doc = "Channel 10"]
            pub const CHANNEL_10: Self = Self::new(10);

            #[doc = "Channel 11"]
            pub const CHANNEL_11: Self = Self::new(11);

            #[doc = "Channel 12"]
            pub const CHANNEL_12: Self = Self::new(12);

            #[doc = "Channel 13"]
            pub const CHANNEL_13: Self = Self::new(13);

            #[doc = "Channel 14"]
            pub const CHANNEL_14: Self = Self::new(14);

            #[doc = "FW Channel"]
            pub const FW_CHANNEL: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Dac0En_SPEC;
        pub type Dac0En = crate::EnumBitfieldStruct<u8, Dac0En_SPEC>;
        impl Dac0En {
            #[doc = "Disabled\n\nDAC0 is powered down, DAC0 logic is reset, DAC0 clocks are gated,  and all DAC0 AC conditions are cleared.  DAC0 configuration and waveform tables are retained."]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Enabled\n\nDAC0 is powered and all logic is enabled and clocked."]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PtcCmp0Cfg_SPEC;
        pub type PtcCmp0Cfg = crate::EnumBitfieldStruct<u8, PtcCmp0Cfg_SPEC>;
        impl PtcCmp0Cfg {
            #[doc = "Configuration 0 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs0"]
            pub const CFG_0: Self = Self::new(0);

            #[doc = "Configuration 1 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs1"]
            pub const CFG_1: Self = Self::new(1);

            #[doc = "Configuration 2 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs2"]
            pub const CFG_2: Self = Self::new(2);

            #[doc = "Configuration 3 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs3"]
            pub const CFG_3: Self = Self::new(3);

            #[doc = "Configuration 4 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs4"]
            pub const CFG_4: Self = Self::new(4);

            #[doc = "Configuration 5 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs5"]
            pub const CFG_5: Self = Self::new(5);

            #[doc = "Configuration 6 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs6"]
            pub const CFG_6: Self = Self::new(6);

            #[doc = "Configuration 7 \n\nMux settings determined by PTC_DYN_CFG_STRUCT_Regs7"]
            pub const CFG_7: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PtcCmp0En_SPEC;
        pub type PtcCmp0En = crate::EnumBitfieldStruct<u8, PtcCmp0En_SPEC>;
        impl PtcCmp0En {
            #[doc = "Disabled\n\nPTC Comparator 0 is powered down, Comparator 0 logic is reset, and Comparator 0 clock is gated.  PTC_COMP0 AC condition is cleared.  PTC_STROBE0 and PTC_RANGE0 are functional if PTC_COMP1_EN is set.  Otherwise those conditions are cleared/disabled.   PTC Comparator 0 configuration is retained."]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Enabled\n\nPTC Comparator 0 is powered and all logic is enabled and clocked."]
            pub const ENABLED: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TtCfg4_SPEC;
    impl crate::sealed::RegSpec for TtCfg4_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Table Configuration 4"]
    pub type TtCfg4 = crate::RegValueT<TtCfg4_SPEC>;

    impl TtCfg4 {
        #[doc = "TAP location for PRB VREF0.\n\nThis field is only used by the Autonomous Controller if PRB_UNLOCK is set.  Otherwise, the field is ignored.\n\nPrior the writing to this field, the following must be met:\n\n1.  PRB.VREF_CTRL0.EN=1 (VREF0 is enabled)\n2.  PRB_VREF0_FW_MODE = 0 (VREF0 is configured for Autonomous Controller control)\n\nThe field is reset only when disabling the AC."]
        #[inline(always)]
        pub fn prb_vref0_val(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xf,
            1,
            0,
            tt_cfg4::PrbVref0Val,
            tt_cfg4::PrbVref0Val,
            TtCfg4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xf,
                1,
                0,
                tt_cfg4::PrbVref0Val,
                tt_cfg4::PrbVref0Val,
                TtCfg4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "PRB VREF0 Firmware Mode\n\nThis field is only used by the Autonomous Controller if PRB_UNLOCK is set.  Otherwise, the field is ignored.\n\nPrior to writing to this field, VREF0 must be enabled (PRB.VREF_CTRL0.EN=1)."]
        #[inline(always)]
        pub fn prb_vref0_fw_mode(
            self,
        ) -> crate::common::RegisterField<
            23,
            0x1,
            1,
            0,
            tt_cfg4::PrbVref0FwMode,
            tt_cfg4::PrbVref0FwMode,
            TtCfg4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                23,
                0x1,
                1,
                0,
                tt_cfg4::PrbVref0FwMode,
                tt_cfg4::PrbVref0FwMode,
                TtCfg4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See PRB_VREF0_VAL"]
        #[inline(always)]
        pub fn prb_vref1_val(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, TtCfg4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,TtCfg4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See PRB_VREF0_FW_MODE"]
        #[inline(always)]
        pub fn prb_vref1_fw_mode(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, TtCfg4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,TtCfg4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TtCfg4 {
        #[inline(always)]
        fn default() -> TtCfg4 {
            <crate::RegValueT<TtCfg4_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod tt_cfg4 {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PrbVref0Val_SPEC;
        pub type PrbVref0Val = crate::EnumBitfieldStruct<u8, PrbVref0Val_SPEC>;
        impl PrbVref0Val {
            #[doc = "VREF0 = 0.06*PRB.VREF_CTRL.CFG"]
            pub const TAP_0: Self = Self::new(0);

            #[doc = "VREF0 = 0.13*PRB.VREF_CTRL.CFG"]
            pub const TAP_1: Self = Self::new(1);

            #[doc = "VREF0 = 0.19*PRB.VREF_CTRL.CFG"]
            pub const TAP_2: Self = Self::new(2);

            #[doc = "VREF0 = 0.25*PRB.VREF_CTRL.CFG"]
            pub const TAP_3: Self = Self::new(3);

            #[doc = "VREF0 = 0.31*PRB.VREF_CTRL.CFG"]
            pub const TAP_4: Self = Self::new(4);

            #[doc = "VREF0 = 0.38*PRB.VREF_CTRL.CFG"]
            pub const TAP_5: Self = Self::new(5);

            #[doc = "VREF0 = 0.44*PRB.VREF_CTRL.CFG"]
            pub const TAP_6: Self = Self::new(6);

            #[doc = "VREF0 = 0.50*PRB.VREF_CTRL.CFG"]
            pub const TAP_7: Self = Self::new(7);

            #[doc = "VREF0 = 0.56*PRB.VREF_CTRL.CFG"]
            pub const TAP_8: Self = Self::new(8);

            #[doc = "VREF0 = 0.63*PRB.VREF_CTRL.CFG"]
            pub const TAP_9: Self = Self::new(9);

            #[doc = "VREF0 = 0.69*PRB.VREF_CTRL.CFG"]
            pub const TAP_10: Self = Self::new(10);

            #[doc = "VREF0 = 0.75*PRB.VREF_CTRL.CFG"]
            pub const TAP_11: Self = Self::new(11);

            #[doc = "VREF0 = 0.81*PRB.VREF_CTRL.CFG"]
            pub const TAP_12: Self = Self::new(12);

            #[doc = "VREF0 = 0.88*PRB.VREF_CTRL.CFG"]
            pub const TAP_13: Self = Self::new(13);

            #[doc = "VREF0 = 0.94*PRB.VREF_CTRL.CFG"]
            pub const TAP_14: Self = Self::new(14);

            #[doc = "VREF0 = 1.00*PRB.VREF_CTRL.CFG"]
            pub const TAP_15: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PrbVref0FwMode_SPEC;
        pub type PrbVref0FwMode = crate::EnumBitfieldStruct<u8, PrbVref0FwMode_SPEC>;
        impl PrbVref0FwMode {
            #[doc = "Disabled (PRB output determined by TT.CFG4.PRB_VREF0_VAL)"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Enabled (PRB output determined by PRB.PRB_VREF_CTRL0.VAL)"]
            pub const ENABLED: Self = Self::new(1);
        }
    }
}
