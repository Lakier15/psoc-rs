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
#[doc = r"SoC memory"]
unsafe impl ::core::marker::Send for super::Socmem {}
unsafe impl ::core::marker::Sync for super::Socmem {}
impl super::Socmem {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Gate keeper control"]
    #[inline(always)]
    pub const fn gk_ctl(&self) -> &'static crate::common::Reg<self::GkCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::GkCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Gate keeper status"]
    #[inline(always)]
    pub const fn gk_status(
        &self,
    ) -> &'static crate::common::Reg<self::GkStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::GkStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Port arbitration control"]
    #[inline(always)]
    pub const fn arb_dyn_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ArbDynCtl_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10usize))
        }
    }

    #[doc = "MPC MMIO read port index control"]
    #[inline(always)]
    pub const fn mpc_read_port_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::MpcReadPortCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::MpcReadPortCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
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
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "ECC match"]
    #[inline(always)]
    pub const fn ecc_match(
        &self,
    ) -> &'static crate::common::Reg<self::EccMatch_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccMatch_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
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
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "SRAM partition power control"]
    #[inline(always)]
    pub const fn pwr_partition_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::PwrPartitionCtl_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x200usize))
        }
    }

    #[doc = "SRAM power partition control Lock"]
    #[inline(always)]
    pub const fn pwr_partition_ctl_lock(
        &self,
    ) -> &'static crate::common::Reg<self::PwrPartitionCtlLock_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrPartitionCtlLock_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(640usize),
            )
        }
    }

    #[doc = "SRAM power switch power up & sequence delay"]
    #[inline(always)]
    pub const fn pwr_delay_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrDelayCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrDelayCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(644usize),
            )
        }
    }

    #[doc = "SRAM power status"]
    #[inline(always)]
    pub const fn pwr_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(648usize),
            )
        }
    }

    #[doc = "SRAM MPC"]
    #[inline(always)]
    pub const fn sram(self) -> crate::socmem::Sram {
        unsafe { crate::socmem::_Sram::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(8192usize)) }
    }

    #[doc = "Port structure"]
    #[inline(always)]
    pub fn port_struct(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::socmem::_PortStruct, 5, 0x1000> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10000usize))
        }
    }

    #[doc = "Power Policy Unit Registers for SOCMEM PPU"]
    #[inline(always)]
    pub const fn ppu_socmem(self) -> crate::socmem::PpuSocmem {
        unsafe {
            crate::socmem::_PpuSocmem::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(131072usize))
        }
    }

    #[doc = "Power Domain controller"]
    #[inline(always)]
    pub const fn socmem(self) -> crate::socmem::Socmem {
        unsafe {
            crate::socmem::_Socmem::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(135168usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl_SPEC;
impl crate::sealed::RegSpec for Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Control"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "Wait states."]
    #[inline(always)]
    pub fn sram_ws(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ctl::SramWs,
        ctl::SramWs,
        Ctl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ctl::SramWs,
            ctl::SramWs,
            Ctl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Wait states."]
    #[inline(always)]
    pub fn srom_ws(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x3,
        1,
        0,
        ctl::SromWs,
        ctl::SromWs,
        Ctl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x3,
            1,
            0,
            ctl::SromWs,
            ctl::SromWs,
            Ctl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Automatic gate keeper control:\n\'0\': Disabled.\n\'1\': Enabled. Before every MMIO register write, ALL ports are automatically closed. After the MMIO register write, the gate keeper control defaults to GK_CTL.OPEN."]
    #[inline(always)]
    pub fn auto_gk(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(65587)
    }
}
pub mod ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct SramWs_SPEC;
    pub type SramWs = crate::EnumBitfieldStruct<u8, SramWs_SPEC>;
    impl SramWs {
        #[doc = "N/A"]
        pub const WS_0: Self = Self::new(0);

        #[doc = "N/A"]
        pub const WS_1: Self = Self::new(1);

        #[doc = "N/A"]
        pub const WS_2: Self = Self::new(2);

        #[doc = "N/A"]
        pub const WS_3: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct SromWs_SPEC;
    pub type SromWs = crate::EnumBitfieldStruct<u8, SromWs_SPEC>;
    impl SromWs {
        #[doc = "N/A"]
        pub const WS_0: Self = Self::new(0);

        #[doc = "N/A"]
        pub const WS_1: Self = Self::new(1);

        #[doc = "N/A"]
        pub const WS_2: Self = Self::new(2);

        #[doc = "N/A"]
        pub const WS_3: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Status"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Write buffer empty. This information is used when\nentering DEEPSLEEP or DEEPSLEEP_RAM system power modes: WB_EMPTY must\nbe \'1\' before a transition to DEEPSLEEP or DEEPSLEEP_RAM system power modes.\n\'0\': Write buffer NOT empty.\n\'1\': Write buffer empty.\nNote: the SoCMEM controller write buffer is only used\nwhen ECC checking is enabled. (ECC_CTL.EN\nis \'1\')."]
    #[inline(always)]
    pub fn wb_empty(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn port_mpc_init_done(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16, 1, 0, Status_SPEC, crate::common::R>::from_register(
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

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct GkCtl_SPEC;
impl crate::sealed::RegSpec for GkCtl_SPEC {
    type DataType = u32;
}

#[doc = "Gate keeper control"]
pub type GkCtl = crate::RegValueT<GkCtl_SPEC>;

impl GkCtl {
    #[doc = "Port gate keeper control:\n\'0\': Close port request. Finishes ongoing AMBA transactions, but does not accept new AMBA transactions.\n\'1\': Open port request.\n\nNote: GK_CTL allows for the creation of atomic sequences (from the perspective of AMBA transactions) of MMIO register writes.\n\nNote: gate keeper control is used to change MMIO register settings in an active system (per TZC400)."]
    #[inline(always)]
    pub fn open(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, GkCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,GkCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for GkCtl {
    #[inline(always)]
    fn default() -> GkCtl {
        <crate::RegValueT<GkCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct GkStatus_SPEC;
impl crate::sealed::RegSpec for GkStatus_SPEC {
    type DataType = u32;
}

#[doc = "Gate keeper status"]
pub type GkStatus = crate::RegValueT<GkStatus_SPEC>;

impl GkStatus {
    #[doc = "Port gate keeper status\n\'0\': Port is closed. A port may be closed under SW MMIO control (GK_CTL) or under HW system control \n\'1\': Port is open.\n\nNote: gate keeper control is used to change MMIO register settings in an active system (per TZC400)."]
    #[inline(always)]
    pub fn open(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, GkStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,GkStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for GkStatus {
    #[inline(always)]
    fn default() -> GkStatus {
        <crate::RegValueT<GkStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ArbDynCtl_SPEC;
impl crate::sealed::RegSpec for ArbDynCtl_SPEC {
    type DataType = u32;
}

#[doc = "Port arbitration control"]
pub type ArbDynCtl = crate::RegValueT<ArbDynCtl_SPEC>;

impl ArbDynCtl {
    #[doc = "Port account increment. Value in the range \\[0, 127\\]. Total available SRAM/SROM bank bandwidth is partitioned into 128 partitions. The CREDIT value specifies what guaranteed relative bandwidth is assigned to the port. E.g., when CREDIT is \'32\', 25 percent of the relative bandwidth is assigned to the port. Note that for absolute bandwidth, the SRAM/SROM frequency and wait states need to be taken into account as well.\n\nAn arbiter/scheduler operation is performed when one or more port requests for a SRAM/SROM bank are present and the SRAM/SROM bank is available for a new request. Each SRAM/SROM bank has a dedicated scheduler. \n\nThe scheduler uses port account values: 9-bit values in the range \\[0, 511\\]. The port account values identify:\n- Non credit-worthy ports (account value in the range \\[0, 255\\]).\n- Credit-worthy ports (account value in the range \\[256, 511\\]).\nIn addition, each port is specified to be either non (less) latency sensitive or latency sensitive (LATENCY). \n\nA scheduler operation is defined as follows:\nIF (\'Any requesting port is a credit-worthy, latency port\')\n  \'Select port with lowest index from requesting, credit-worthy, latency ports\'\nELSE IF (\'Any requesting port is a credit-worthy, non latency port\')\n  \'Select port with lowest index from requesting, credit-worthy, non latency ports\'\nELSE IF (\'Any requesting port is a non credit-worthy, latency port\')\n  \'Select port with lowest index from requesting, non credit-worthy, latency ports\'\nELSE IF (\'Any requesting port is a non credit-worthy, non latency port\')\n  \'Select port with lowest index from requesting, non credit-worthy, non latency ports\'\n\nAfter a scheduler operation, account values are updated:\n- The selected port\'s account is incremented by CREDIT and decremented with \'128\'. If ECC is enabled AND the transaction was a partial write, an additional \'128\' is decremented, because two transactions (read-modify-write) are needed to change the ECC.  Clipping to \'0\' is performed to prevent negative values.\n- Non-selected port account are increment by CREDIT, if the current account value is less than \'256\'. Otherwise, the port account value is not updated."]
    #[inline(always)]
    pub fn credit(
        self,
    ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, ArbDynCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7f,1,0,u8,u8,ArbDynCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if the port is latency sensitive.\n\'0\': Non latency sensitive or less latency sensitive (e.g. a DMA controller).\n\'1\': Latency sensitive (e.g. a CPU or a real-time master such as a sound or display controller).\n\nAs described above, the scheduler favors latency sensitive masters over non latency sensitive masters."]
    #[inline(always)]
    pub fn latency(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ArbDynCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,ArbDynCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ArbDynCtl {
    #[inline(always)]
    fn default() -> ArbDynCtl {
        <crate::RegValueT<ArbDynCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MpcReadPortCtl_SPEC;
impl crate::sealed::RegSpec for MpcReadPortCtl_SPEC {
    type DataType = u32;
}

#[doc = "MPC MMIO read port index control"]
pub type MpcReadPortCtl = crate::RegValueT<MpcReadPortCtl_SPEC>;

impl MpcReadPortCtl {
    #[doc = "specifies port index for any MPC read access using SOCMEM.SRAM_MPC/SROM_MPC.\n0- Any SW MPC MMIO read through SOCMEM.SRAM/SROM_MPC is from port-0.\n1- Any SW MPC MMIO read through SOCMEM.SRAM/SROM_MPC is from port-1.\n.\n.\n15- Any SW MPC MMIO read through SOCMEM.SRAM/SROM_MPC is from port-15.\n\nNote that INDEX field value programmed by SW must be between 0 and one less than number of configured SOCMEM ports (number of ports is design time config option using parameter PORT_NR).\n\nIMPORTANT:\nWhen MPC.CTRL.AUTO_INC is 1, each read access will auto-increment MPC.BLK_IDX in the port specified by MPC_READ_PORT_CTL.INDEX; not all ports are updated.  Each write access will auto-increment MPC.BLK_IDX.VALUE in all ports.  When MPC.CTRL.AUTO_INC is 1, to ensure that all ports are initialized correctly, write to MPC.BLK_IDX.VALUE before any series of writes to MPC.BLK_LUT.  Writing to MPC.BLK_IDX.VALUE sets the index in all ports to the same value."]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, MpcReadPortCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,MpcReadPortCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for MpcReadPortCtl {
    #[inline(always)]
    fn default() -> MpcReadPortCtl {
        <crate::RegValueT<MpcReadPortCtl_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "ECC enable:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn en(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1,
        1,
        0,
        ecc_ctl::En,
        ecc_ctl::En,
        EccCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1,
            1,
            0,
            ecc_ctl::En,
            ecc_ctl::En,
            EccCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "ECC auto correction:\n\'0\': Disabled. Corrected ECC errors are ONLY HW corrected \'on-the-fly\' (not corrected in the SRAM). Fault reporting is enabled.\n\'1\': Enabled. Correctable ECC errors are HW corrected \'on-the-fly\' and in the SRAM, without CPU intervention. Fault reporting is enabled.\n\nNote: This field is ignored when EN is \'0\' or when CHECK_EN is \'0\'."]
    #[inline(always)]
    pub fn auto_correct(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "ECC parity injection:\n\'0\': Disabled.\n\'1\': Enabled. Instead of calculating the parity from the transfer\'s write data, the parity is taken from PARITY upon a match of the transfer\'s write address with ECC_MATCH.WORD_ADDR (no match is performed on the transfer\'s write strobes/mask).\n\nNote: Parity injection invalidates the write buffer for this word address. If only a part of 64-bit data word is written AND consistency should be maintained, STATUS.ALL_WB_EMPTY is \'1\' should be checked before.\n\nNote: This field is ignored when EN is \'0\'."]
    #[inline(always)]
    pub fn inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "ECC checking enable:\n\'0\': Disabled. No ECC checking and associated bus errors. No fault reporting. Intended for SRAM initialization.\n\'1\': Enabled.\n\nNote: This field is ignored when EN is \'0\'."]
    #[inline(always)]
    pub fn check_en(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Injected parity."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccCtl {
    #[inline(always)]
    fn default() -> EccCtl {
        <crate::RegValueT<EccCtl_SPEC> as RegisterValue<_>>::new(3)
    }
}
pub mod ecc_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct En_SPEC;
    pub type En = crate::EnumBitfieldStruct<u8, En_SPEC>;
    impl En {
        #[doc = "N/A"]
        pub const ECC_DISABLED: Self = Self::new(0);

        #[doc = "N/A"]
        pub const ECC_ENABLED: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccMatch_SPEC;
impl crate::sealed::RegSpec for EccMatch_SPEC {
    type DataType = u32;
}

#[doc = "ECC match"]
pub type EccMatch = crate::RegValueT<EccMatch_SPEC>;

impl EccMatch {
    #[doc = "Specifies the 8-Byte word address where a specific parity is injected.\n- On a write transfer to this word address, the parity (ECC_CTL.PARITY) is injected (if ECC_CTL.INJ_EN is \'1\')."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<3, 0x1fffff, 1, 0, u32, u32, EccMatch_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<3,0x1fffff,1,0,u32,u32,EccMatch_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccMatch {
    #[inline(always)]
    fn default() -> EccMatch {
        <crate::RegValueT<EccMatch_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "Indicates the amount of accessible SRAM in this device. The value in this field is effectively write-once (it is only possible to set bits to \'1\', not clear them to \'0\'). Accesses to non-accessible SRAM return a bus error. Wounding control is rounded to next power of two bytes.\n\'0\': entire memory accessible\n\'1\': first 1/2 of the memory accessible.\n\'2\': first 1/4 of the memory accessible.\n\'3\': first 1/8 of the memory accessible.\n\'4\': first 1/16 of the memory accessible.\n\'5\': first 1/32 of the memory accessible.\n\'6\': first 1/64 of the memory accessible.\n\'7\': first 1/128 of the memory accessible."]
    #[inline(always)]
    pub fn wound(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Wounding_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,Wounding_SPEC,crate::common::RW>::from_register(self,0)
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
pub struct PwrPartitionCtl_SPEC;
impl crate::sealed::RegSpec for PwrPartitionCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAM partition power control"]
pub type PwrPartitionCtl = crate::RegValueT<PwrPartitionCtl_SPEC>;

impl PwrPartitionCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn act_off(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, PwrPartitionCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,PwrPartitionCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ret_off(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, PwrPartitionCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,PwrPartitionCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrPartitionCtl {
    #[inline(always)]
    fn default() -> PwrPartitionCtl {
        <crate::RegValueT<PwrPartitionCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrPartitionCtlLock_SPEC;
impl crate::sealed::RegSpec for PwrPartitionCtlLock_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power partition control Lock"]
pub type PwrPartitionCtlLock = crate::RegValueT<PwrPartitionCtlLock_SPEC>;

impl PwrPartitionCtlLock {
    #[doc = "Prohibits Read/Write access to PWR_PARTITION_CTL register when this field is not equal to 0.  Requires at least two different writes to unlock.\nNote that this field is 2 bits to force multiple writes only.\nBy default AHB reads/writes to PWR_PARTITION_CTL register are locked."]
    #[inline(always)]
    pub fn pwr_partition_ctl_lock(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        pwr_partition_ctl_lock::PwrPartitionCtlLock,
        pwr_partition_ctl_lock::PwrPartitionCtlLock,
        PwrPartitionCtlLock_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            pwr_partition_ctl_lock::PwrPartitionCtlLock,
            pwr_partition_ctl_lock::PwrPartitionCtlLock,
            PwrPartitionCtlLock_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrPartitionCtlLock {
    #[inline(always)]
    fn default() -> PwrPartitionCtlLock {
        <crate::RegValueT<PwrPartitionCtlLock_SPEC> as RegisterValue<_>>::new(3)
    }
}
pub mod pwr_partition_ctl_lock {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrPartitionCtlLock_SPEC;
    pub type PwrPartitionCtlLock = crate::EnumBitfieldStruct<u8, PwrPartitionCtlLock_SPEC>;
    impl PwrPartitionCtlLock {
        #[doc = "No effect"]
        pub const NO_CHG: Self = Self::new(0);

        #[doc = "Clears bit 0"]
        pub const CLR_0: Self = Self::new(1);

        #[doc = "Clears bit 1"]
        pub const CLR_1: Self = Self::new(2);

        #[doc = "Sets both bits 0 and 1"]
        pub const SET_01: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrDelayCtl_SPEC;
impl crate::sealed::RegSpec for PwrDelayCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power switch power up & sequence delay"]
pub type PwrDelayCtl = crate::RegValueT<PwrDelayCtl_SPEC>;

impl PwrDelayCtl {
    #[doc = "Number of IMO clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn up(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, PwrDelayCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,PwrDelayCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of IMO clock cycles delay needed for sequence-0 of SRAM power transition"]
    #[inline(always)]
    pub fn seq0_delay(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, PwrDelayCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,PwrDelayCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of IMO clock cycles delay needed for sequence-1 of SRAM power transition"]
    #[inline(always)]
    pub fn seq1_delay(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, PwrDelayCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,PwrDelayCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrDelayCtl {
    #[inline(always)]
    fn default() -> PwrDelayCtl {
        <crate::RegValueT<PwrDelayCtl_SPEC> as RegisterValue<_>>::new(151126025)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrStatus_SPEC;
impl crate::sealed::RegSpec for PwrStatus_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power status"]
pub type PwrStatus = crate::RegValueT<PwrStatus_SPEC>;

impl PwrStatus {
    #[doc = "After a PWR_PARTITION_CTL.OFF change this flag indicates if the new power mode has taken effect or not. \n1: Indicates change is effective;\n0: Indicates change is in progress;"]
    #[inline(always)]
    pub fn pwr_done(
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
        <crate::RegValueT<PwrStatus_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc = "SRAM MPC"]
#[non_exhaustive]
pub struct _Sram;

#[doc = "SRAM MPC"]
pub type Sram = &'static _Sram;

unsafe impl ::core::marker::Sync for _Sram {}
impl _Sram {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "MPC Memory Protection Controller registers"]
    #[inline(always)]
    pub const fn mpc(self) -> crate::socmem::sram::Mpc {
        unsafe { crate::socmem::sram::_Mpc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }
}

unsafe impl AsPtr for _Sram {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod sram {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "MPC Memory Protection Controller registers"]
    #[non_exhaustive]
    pub struct _Mpc;

    #[doc = "MPC Memory Protection Controller registers"]
    pub type Mpc = &'static _Mpc;

    unsafe impl ::core::marker::Sync for _Mpc {}
    impl _Mpc {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
        #[inline(always)]
        pub const fn cfg(&self) -> &'static crate::common::Reg<mpc::Cfg_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::Cfg_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
        #[inline(always)]
        pub const fn ctrl(&self) -> &'static crate::common::Reg<mpc::Ctrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::Ctrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(256usize),
                )
            }
        }

        #[doc = "Max value of block-based index register"]
        #[inline(always)]
        pub const fn blk_max(
            &self,
        ) -> &'static crate::common::Reg<mpc::BlkMax_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<mpc::BlkMax_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(260usize),
                )
            }
        }

        #[doc = "Block size & initialization in progress"]
        #[inline(always)]
        pub const fn blk_cfg(
            &self,
        ) -> &'static crate::common::Reg<mpc::BlkCfg_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<mpc::BlkCfg_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(264usize),
                )
            }
        }

        #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
        #[inline(always)]
        pub const fn blk_idx(
            &self,
        ) -> &'static crate::common::Reg<mpc::BlkIdx_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::BlkIdx_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(268usize),
                )
            }
        }

        #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
        #[inline(always)]
        pub const fn blk_lut(
            &self,
        ) -> &'static crate::common::Reg<mpc::BlkLut_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::BlkLut_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(272usize),
                )
            }
        }

        #[doc = "Control register with lock bit and auto-increment only"]
        #[inline(always)]
        pub const fn rot_ctrl(
            &self,
        ) -> &'static crate::common::Reg<mpc::RotCtrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::RotCtrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(512usize),
                )
            }
        }

        #[doc = "Max value of block-based index register for ROT"]
        #[inline(always)]
        pub const fn rot_blk_max(
            &self,
        ) -> &'static crate::common::Reg<mpc::RotBlkMax_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<mpc::RotBlkMax_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(520usize),
                )
            }
        }

        #[doc = "Same as BLK_CFG"]
        #[inline(always)]
        pub const fn rot_blk_cfg(
            &self,
        ) -> &'static crate::common::Reg<mpc::RotBlkCfg_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<mpc::RotBlkCfg_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(524usize),
                )
            }
        }

        #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
        #[inline(always)]
        pub const fn rot_blk_idx(
            &self,
        ) -> &'static crate::common::Reg<mpc::RotBlkIdx_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::RotBlkIdx_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(528usize),
                )
            }
        }

        #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
        #[inline(always)]
        pub const fn rot_blk_pc(
            &self,
        ) -> &'static crate::common::Reg<mpc::RotBlkPc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::RotBlkPc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(532usize),
                )
            }
        }

        #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
        #[inline(always)]
        pub const fn rot_blk_lut(
            &self,
        ) -> &'static crate::common::Reg<mpc::RotBlkLut_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mpc::RotBlkLut_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(536usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Mpc {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod mpc {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Cfg_SPEC;
        impl crate::sealed::RegSpec for Cfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
        pub type Cfg = crate::RegValueT<Cfg_SPEC>;

        impl Cfg {
            #[doc = "Response Configuration for Security and PC violations\n0: Read-Zero Write Ignore (RAZ/WI)\n1: Bus Error"]
            #[inline(always)]
            pub fn response(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Cfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct Ctrl_SPEC;
        impl crate::sealed::RegSpec for Ctrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
        pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

        impl Ctrl {
            #[doc = "Auto-increment BLK_IDX by 1 for this protection context as a side effect of each read/write access to BLK_LUT"]
            #[inline(always)]
            pub fn auto_inc(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Security lockdown for this protection context. Software can set this bit but not clear it once set.  When set, write operations to BLK_LUT are not possible  from this protection context. Setting LOCK also blocks writes to CTRL itself (for that PC copy). All writes are ignored."]
            #[inline(always)]
            pub fn lock(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ctrl {
            #[inline(always)]
            fn default() -> Ctrl {
                <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(256)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct BlkMax_SPEC;
        impl crate::sealed::RegSpec for BlkMax_SPEC {
            type DataType = u32;
        }

        #[doc = "Max value of block-based index register"]
        pub type BlkMax = crate::RegValueT<BlkMax_SPEC>;

        impl BlkMax {
            #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; See product datasheet for details on protection of external memories."]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                BlkMax_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    BlkMax_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for BlkMax {
            #[inline(always)]
            fn default() -> BlkMax {
                <crate::RegValueT<BlkMax_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct BlkCfg_SPEC;
        impl crate::sealed::RegSpec for BlkCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Block size & initialization in progress"]
        pub type BlkCfg = crate::RegValueT<BlkCfg_SPEC>;

        impl BlkCfg {
            #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ... up to 15: 1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
            #[inline(always)]
            pub fn block_size(
                self,
            ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, BlkCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0xf,1,0,u8,u8,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to BLK_LUT is blocked (BLK_IDX increment is also ignored). The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
            #[inline(always)]
            pub fn init_in_progress(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for BlkCfg {
            #[inline(always)]
            fn default() -> BlkCfg {
                <crate::RegValueT<BlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct BlkIdx_SPEC;
        impl crate::sealed::RegSpec for BlkIdx_SPEC {
            type DataType = u32;
        }

        #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
        pub type BlkIdx = crate::RegValueT<BlkIdx_SPEC>;

        impl BlkIdx {
            #[doc = "Index value for accessing block-based lookup table using BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                BlkIdx_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    BlkIdx_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for BlkIdx {
            #[inline(always)]
            fn default() -> BlkIdx {
                <crate::RegValueT<BlkIdx_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct BlkLut_SPEC;
        impl crate::sealed::RegSpec for BlkLut_SPEC {
            type DataType = u32;
        }

        #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
        pub type BlkLut = crate::RegValueT<BlkLut_SPEC>;

        impl BlkLut {
            #[doc = "NS bit for block 0 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 1 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 2 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 3 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 4 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns4(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 5 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns5(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 6 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns6(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 7 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns7(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 8 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns8(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 9 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns9(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 10 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns10(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 11 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns11(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 12 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns12(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 13 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns13(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 14 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns14(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 15 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns15(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 16 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns16(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 17 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns17(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 18 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns18(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 19 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns19(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 20 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns20(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 21 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns21(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<21,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 22 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns22(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<22,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 23 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns23(
                self,
            ) -> crate::common::RegisterFieldBool<23, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<23,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 24 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns24(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 25 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns25(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 26 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns26(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 27 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns27(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 28 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns28(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 29 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns29(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<29,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 30 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns30(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "NS bit for block 31 based on BLK_IDX"]
            #[inline(always)]
            pub fn attr_ns31(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for BlkLut {
            #[inline(always)]
            fn default() -> BlkLut {
                <crate::RegValueT<BlkLut_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RotCtrl_SPEC;
        impl crate::sealed::RegSpec for RotCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Control register with lock bit and auto-increment only"]
        pub type RotCtrl = crate::RegValueT<RotCtrl_SPEC>;

        impl RotCtrl {
            #[doc = "Auto-increment BLK_IDX by 1 for each read/write of ROT_BLK_LUT"]
            #[inline(always)]
            pub fn auto_inc(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, RotCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Security lockdown for the root-of-trust configuration registers. Software can set this bit but not clear it once set.  When set, write operations to ROT_BLK_LUT are not possible. Write is ignored."]
            #[inline(always)]
            pub fn lock(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RotCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RotCtrl {
            #[inline(always)]
            fn default() -> RotCtrl {
                <crate::RegValueT<RotCtrl_SPEC> as RegisterValue<_>>::new(256)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RotBlkMax_SPEC;
        impl crate::sealed::RegSpec for RotBlkMax_SPEC {
            type DataType = u32;
        }

        #[doc = "Max value of block-based index register for ROT"]
        pub type RotBlkMax = crate::RegValueT<RotBlkMax_SPEC>;

        impl RotBlkMax {
            #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RotBlkMax_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RotBlkMax_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RotBlkMax {
            #[inline(always)]
            fn default() -> RotBlkMax {
                <crate::RegValueT<RotBlkMax_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RotBlkCfg_SPEC;
        impl crate::sealed::RegSpec for RotBlkCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Same as BLK_CFG"]
        pub type RotBlkCfg = crate::RegValueT<RotBlkCfg_SPEC>;

        impl RotBlkCfg {
            #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ...up to 15:1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
            #[inline(always)]
            pub fn block_size(
                self,
            ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RotBlkCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0xf,1,0,u8,u8,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to ROT_BLK_LUT is RAZWI. The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
            #[inline(always)]
            pub fn init_in_progress(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RotBlkCfg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RotBlkCfg {
            #[inline(always)]
            fn default() -> RotBlkCfg {
                <crate::RegValueT<RotBlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RotBlkIdx_SPEC;
        impl crate::sealed::RegSpec for RotBlkIdx_SPEC {
            type DataType = u32;
        }

        #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
        pub type RotBlkIdx = crate::RegValueT<RotBlkIdx_SPEC>;

        impl RotBlkIdx {
            #[doc = "Index value for accessing block-based lookup table using ROT_BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RotBlkIdx_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RotBlkIdx_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RotBlkIdx {
            #[inline(always)]
            fn default() -> RotBlkIdx {
                <crate::RegValueT<RotBlkIdx_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RotBlkPc_SPEC;
        impl crate::sealed::RegSpec for RotBlkPc_SPEC {
            type DataType = u32;
        }

        #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
        pub type RotBlkPc = crate::RegValueT<RotBlkPc_SPEC>;

        impl RotBlkPc {
            #[doc = "Specify PC values for ROT_BLK_IDX and ROT_BLK_LUT"]
            #[inline(always)]
            pub fn pc(
                self,
            ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RotBlkPc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xf,1,0,u8,u8,RotBlkPc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RotBlkPc {
            #[inline(always)]
            fn default() -> RotBlkPc {
                <crate::RegValueT<RotBlkPc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RotBlkLut_SPEC;
        impl crate::sealed::RegSpec for RotBlkLut_SPEC {
            type DataType = u32;
        }

        #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
        pub type RotBlkLut = crate::RegValueT<RotBlkLut_SPEC>;

        impl RotBlkLut {
            #[doc = "W/R/NS bits for block 0 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr0(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 1 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr1(
                self,
            ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    4,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 2 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr2(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 3 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr3(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7,
                1,
                0,
                u8,
                u8,
                RotBlkLut_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 4 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr4(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x7,
                1,
                0,
                u8,
                u8,
                RotBlkLut_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 5 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr5(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x7,
                1,
                0,
                u8,
                u8,
                RotBlkLut_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 6 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr6(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x7,
                1,
                0,
                u8,
                u8,
                RotBlkLut_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "W/R/NS bits for block 7 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
            #[inline(always)]
            pub fn attr7(
                self,
            ) -> crate::common::RegisterField<
                28,
                0x7,
                1,
                0,
                u8,
                u8,
                RotBlkLut_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RotBlkLut {
            #[inline(always)]
            fn default() -> RotBlkLut {
                <crate::RegValueT<RotBlkLut_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "Port structure"]
#[non_exhaustive]
pub struct _PortStruct;

#[doc = "Port structure"]
pub type PortStruct = &'static _PortStruct;

unsafe impl ::core::marker::Sync for _PortStruct {}
impl _PortStruct {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Patch control"]
    #[inline(always)]
    pub const fn patch_ctl(
        &self,
    ) -> &'static crate::common::Reg<port_struct::PatchCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<port_struct::PatchCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Patch status"]
    #[inline(always)]
    pub const fn patch_status(
        &self,
    ) -> &'static crate::common::Reg<port_struct::PatchStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<port_struct::PatchStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Patch SROM boundary"]
    #[inline(always)]
    pub const fn patch_srom(
        &self,
    ) -> &'static crate::common::Reg<port_struct::PatchSrom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<port_struct::PatchSrom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Patch SRAM address"]
    #[inline(always)]
    pub const fn patch_sram(
        &self,
    ) -> &'static crate::common::Reg<port_struct::PatchSram_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<port_struct::PatchSram_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Patch configuration"]
    #[inline(always)]
    pub const fn patch_cfg(
        &self,
    ) -> &'static crate::common::Reg<port_struct::PatchCfg_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<port_struct::PatchCfg_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Patch structure control"]
    #[inline(always)]
    pub const fn patch_struct_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<port_struct::PatchStructCtl_SPEC, crate::common::RW>,
        512,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }
}

unsafe impl AsPtr for _PortStruct {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod port_struct {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PatchCtl_SPEC;
    impl crate::sealed::RegSpec for PatchCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Patch control"]
    pub type PatchCtl = crate::RegValueT<PatchCtl_SPEC>;

    impl PatchCtl {
        #[doc = "Patching enable:\n\'0\': Disabled.\n\'1\': Enabled."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, PatchCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,PatchCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PatchCtl {
        #[inline(always)]
        fn default() -> PatchCtl {
            <crate::RegValueT<PatchCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PatchStatus_SPEC;
    impl crate::sealed::RegSpec for PatchStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Patch status"]
    pub type PatchStatus = crate::RegValueT<PatchStatus_SPEC>;

    impl PatchStatus {
        #[doc = "Match index of the patch structure that produced the most recent valid address match. The index is in the range \\[0, PATCH_NR-1\\]."]
        #[inline(always)]
        pub fn patch_idx(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1ff,
            1,
            0,
            u16,
            u16,
            PatchStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0x1ff,
                1,
                0,
                u16,
                u16,
                PatchStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Validity of PATCH_IDX:\n\'0\': Not valid.\n\'1\': Valid."]
        #[inline(always)]
        pub fn patch_valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, PatchStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<31,1,0,PatchStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PatchStatus {
        #[inline(always)]
        fn default() -> PatchStatus {
            <crate::RegValueT<PatchStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PatchSrom_SPEC;
    impl crate::sealed::RegSpec for PatchSrom_SPEC {
        type DataType = u32;
    }

    #[doc = "Patch SROM boundary"]
    pub type PatchSrom = crate::RegValueT<PatchSrom_SPEC>;

    impl PatchSrom {
        #[doc = "Specifies the boundary between non-patchable and patchable SROM memory locations (the address specifies the first patchable SROM memory location). The SROM is divided into two partitions:\n- The first/lower partition is non-patchable. This partition may be used to provide an immutable \'root of trust\'.\n- The second/high partition is patchable. This partition may be used for FW that requires updates.\n\nNote: Higher bit indices reflect the SROM location in the memory map. When BOUNDARY equals the SROM base address, the complete SROM is patchable. When ADDR equal the SROM base address plus the SROM size, the complete SROM is non-patchable."]
        #[inline(always)]
        pub fn boundary(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PatchSrom_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                PatchSrom_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PatchSrom {
        #[inline(always)]
        fn default() -> PatchSrom {
            <crate::RegValueT<PatchSrom_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PatchSram_SPEC;
    impl crate::sealed::RegSpec for PatchSram_SPEC {
        type DataType = u32;
    }

    #[doc = "Patch SRAM address"]
    pub type PatchSram = crate::RegValueT<PatchSram_SPEC>;

    impl PatchSram {
        #[doc = "Patch address. This address is the start/base address of a SRAM memory region that holds the patch data. The address should be aligned. Specifically, the address is a multiple of the patch data memory region size. The patch data memory size is defined as follows: PATCH_NR * PATCH_SIZE Bytes (assuming PATCH_NR is a power of two)"]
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
            PatchSram_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                PatchSram_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PatchSram {
        #[inline(always)]
        fn default() -> PatchSram {
            <crate::RegValueT<PatchSram_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PatchCfg_SPEC;
    impl crate::sealed::RegSpec for PatchCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Patch configuration"]
    pub type PatchCfg = crate::RegValueT<PatchCfg_SPEC>;

    impl PatchCfg {
        #[doc = "Patch number; i.e. number of patch structures. Legal range: \\[0, 512\\]."]
        #[inline(always)]
        pub fn patch_nr(
            self,
        ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, PatchCfg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,PatchCfg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Patch size; i.e. number of Bytes that are \'patched\' by a single patch structure:\n\'0\': 8 Bytes.\n\'1\': 16 Bytes.\n\'2\': 32 Bytes.\n\'3\': 64 Bytes."]
        #[inline(always)]
        pub fn patch_size(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, PatchCfg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,PatchCfg_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PatchCfg {
        #[inline(always)]
        fn default() -> PatchCfg {
            <crate::RegValueT<PatchCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PatchStructCtl_SPEC;
    impl crate::sealed::RegSpec for PatchStructCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Patch structure control"]
    pub type PatchStructCtl = crate::RegValueT<PatchStructCtl_SPEC>;

    impl PatchStructCtl {
        #[doc = "Patch structure validity:\n\'0\': Not valid.\n\'1\': Valid.\n\nNote: VALID uses the bit field \'0\' location, rather than the more typical bit field \'31\' location. This architecture decision was made to allow for SROM location anywhere in a 32-bit address space, and not require extensive address manipulation when accessing PATCH_CTL.MATCH_ADDR."]
        #[inline(always)]
        pub fn valid(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, PatchStructCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,PatchStructCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Match address. SROM accesses are matched/compared to this address. An address match results into patching/redirection of the SROM access (if PATCH_CTL.ENABLED is \'1\'): the SROM access is redirected to an SRAM access. The PATCH_SRAM register and the \'matching\' patch structure index determine the SRAM access address. Specifically, given an index i, the SRAM access address is given by: PATCH_SRAM.ADDR + i * \'patch size\', where patch size is the number of Bytes that are patched by a single patch structure (2 ^ (3+CFG.PATCH_SIZE)).\n\nThe MATCH_ADDR\\[\\] bit range is dependent on two design time configuration parameters:\n- The lowest index is determined by PATCH_SIZE. E.g., a 8 Byte patch size uses \'3\' as the lowest bit index, a 16 Byte patch size uses \'4\' as the lowest bit index, etc. Unused lower bit indices are \'0\'.\n- The highest index is determined by the SROM size as specified by SROM_MASK (the next power of two multiple of the SROM size). E.g., a 0xffff:0000 mask specifies a 64 KByte SROM size and uses \'15\' as the highest bit index, a 0xfff0:0000 mask specifies a 1 MByte SROM size and uses \'19\' as the highest bit index, etc. Unused higher bit indices reflect the SROM location in the address space."]
        #[inline(always)]
        pub fn match_addr(
            self,
        ) -> crate::common::RegisterField<
            3,
            0x1fffffff,
            1,
            0,
            u32,
            u32,
            PatchStructCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                3,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                PatchStructCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PatchStructCtl {
        #[inline(always)]
        fn default() -> PatchStructCtl {
            <crate::RegValueT<PatchStructCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Power Policy Unit Registers for SOCMEM PPU"]
#[non_exhaustive]
pub struct _PpuSocmem;

#[doc = "Power Policy Unit Registers for SOCMEM PPU"]
pub type PpuSocmem = &'static _PpuSocmem;

unsafe impl ::core::marker::Sync for _PpuSocmem {}
impl _PpuSocmem {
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
    ) -> &'static crate::common::Reg<ppu_socmem::Pwpr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pwpr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Power Mode Emulation Register"]
    #[inline(always)]
    pub const fn pmer(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pmer_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pmer_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Power Status Register"]
    #[inline(always)]
    pub const fn pwsr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pwsr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pwsr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Device Interface Input Current Status Register"]
    #[inline(always)]
    pub const fn disr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Disr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Disr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Miscellaneous Input Current Status Register"]
    #[inline(always)]
    pub const fn misr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Misr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Misr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Stored Status Register"]
    #[inline(always)]
    pub const fn stsr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Stsr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Stsr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Unlock register"]
    #[inline(always)]
    pub const fn unlk(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Unlk_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Unlk_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Power Configuration Register"]
    #[inline(always)]
    pub const fn pwcr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pwcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pwcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Power Mode Transition Configuration Register"]
    #[inline(always)]
    pub const fn ptcr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Ptcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Ptcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Interrupt Mask Register"]
    #[inline(always)]
    pub const fn imr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Imr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Imr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Additional Interrupt Mask Register"]
    #[inline(always)]
    pub const fn aimr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Aimr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Aimr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Interrupt Status Register"]
    #[inline(always)]
    pub const fn isr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Isr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Isr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Additional Interrupt Status Register"]
    #[inline(always)]
    pub const fn aisr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Aisr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Aisr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "Input Edge Sensitivity Register"]
    #[inline(always)]
    pub const fn iesr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Iesr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Iesr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Operating Mode Active Edge Sensitivity Register"]
    #[inline(always)]
    pub const fn opsr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Opsr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Opsr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Functional Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn funrr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Funrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Funrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Full Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn fulrr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Fulrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Fulrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "Memory Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn memrr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Memrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Memrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Power Mode Entry Delay Register 0"]
    #[inline(always)]
    pub const fn edtr0(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Edtr0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Edtr0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(352usize),
            )
        }
    }

    #[doc = "Power Mode Entry Delay Register 1"]
    #[inline(always)]
    pub const fn edtr1(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Edtr1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Edtr1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(356usize),
            )
        }
    }

    #[doc = "Device Control Delay Configuration Register 0"]
    #[inline(always)]
    pub const fn dcdr0(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Dcdr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Dcdr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(368usize),
            )
        }
    }

    #[doc = "Device Control Delay Configuration Register 1"]
    #[inline(always)]
    pub const fn dcdr1(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Dcdr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Dcdr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(372usize),
            )
        }
    }

    #[doc = "PPU Identification Register 0"]
    #[inline(always)]
    pub const fn idr0(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Idr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Idr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4016usize),
            )
        }
    }

    #[doc = "PPU Identification Register 1"]
    #[inline(always)]
    pub const fn idr1(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Idr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Idr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4020usize),
            )
        }
    }

    #[doc = "Implementation Identification Register"]
    #[inline(always)]
    pub const fn iidr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Iidr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Iidr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4040usize),
            )
        }
    }

    #[doc = "Architecture Identification Register"]
    #[inline(always)]
    pub const fn aidr(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Aidr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Aidr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4044usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID4)"]
    #[inline(always)]
    pub const fn pid4(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pid4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pid4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4048usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID0)"]
    #[inline(always)]
    pub const fn pid0(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pid0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pid0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4064usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID1)"]
    #[inline(always)]
    pub const fn pid1(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pid1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pid1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4068usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID2)"]
    #[inline(always)]
    pub const fn pid2(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pid2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pid2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4072usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID3)"]
    #[inline(always)]
    pub const fn pid3(
        &self,
    ) -> &'static crate::common::Reg<ppu_socmem::Pid3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Pid3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4076usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID0)"]
    #[inline(always)]
    pub const fn id0(&self) -> &'static crate::common::Reg<ppu_socmem::Id0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Id0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4080usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID1)"]
    #[inline(always)]
    pub const fn id1(&self) -> &'static crate::common::Reg<ppu_socmem::Id1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Id1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4084usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID2)"]
    #[inline(always)]
    pub const fn id2(&self) -> &'static crate::common::Reg<ppu_socmem::Id2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Id2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4088usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID3)"]
    #[inline(always)]
    pub const fn id3(&self) -> &'static crate::common::Reg<ppu_socmem::Id3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_socmem::Id3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4092usize),
            )
        }
    }
}

unsafe impl AsPtr for _PpuSocmem {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ppu_socmem {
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
        #[doc = "Power mode policy.  When static power mode transitions are enabled, PWR_DYN_EN is set to 0, this is the target power mode for the PPU.  When dynamic power mode transitions are enabled, PWR_DYN_EN is set to 1, this is the minimum power mode for the PPU.\n\nThis PPU supports the following modes: OFF(0), MEM_RET(2), ON(8).  Do not use WARM_RST(9) or other unsupported modes."]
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
            <crate::RegValueT<Pwpr_SPEC> as RegisterValue<_>>::new(264)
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
            <crate::RegValueT<Pwcr_SPEC> as RegisterValue<_>>::new(771)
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
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Imr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn emu_deny_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Imr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn locked_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Imr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Imr {
        #[inline(always)]
        fn default() -> Imr {
            <crate::RegValueT<Imr_SPEC> as RegisterValue<_>>::new(58)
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
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Aimr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sta_policy_op_irq_mask(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Aimr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Aimr {
        #[inline(always)]
        fn default() -> Aimr {
            <crate::RegValueT<Aimr_SPEC> as RegisterValue<_>>::new(30)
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

        #[doc = "DEVACTIVE 1 edge sensitivity."]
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

        #[doc = "N/A"]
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
            <crate::RegValueT<Dcdr0_SPEC> as RegisterValue<_>>::new(0)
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
        #[doc = "No. of Device Interface Channels.  The device enumeration is:\nDevice 0: SOCMEM SEQ between between SOCMEM MMIO, ports & Banks.\nDevice 1: SRSS PDCM"]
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
            <crate::RegValueT<Idr0_SPEC> as RegisterValue<_>>::new(273876226)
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
            <crate::RegValueT<Idr1_SPEC> as RegisterValue<_>>::new(16)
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
            <crate::RegValueT<Iidr_SPEC> as RegisterValue<_>>::new(190841915)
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
        #[doc = "JEP106_ID bits \\[6:4\\]"]
        #[inline(always)]
        pub fn implementer_6_4(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Pid2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,Pid2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Constant HIGH"]
        #[inline(always)]
        pub fn const_high(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pid2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3, 1, 0, Pid2_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Constant LOW  Revision (4 bits)"]
        #[inline(always)]
        pub fn rev_const(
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

#[doc = "Power Domain controller"]
#[non_exhaustive]
pub struct _Socmem;

#[doc = "Power Domain controller"]
pub type Socmem = &'static _Socmem;

unsafe impl ::core::marker::Sync for _Socmem {}
impl _Socmem {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Power Domain Controller"]
    #[inline(always)]
    pub const fn pd(self) -> crate::socmem::socmem::Pd {
        unsafe { crate::socmem::socmem::_Pd::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }
}

unsafe impl AsPtr for _Socmem {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod socmem {
    #[allow(unused_imports)]
    use crate::common::*;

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
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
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
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                PwrUpDelay_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    PwrUpDelay_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Load value for counter running on clk_pwr (10MHz) providing the timing from weak MEM switch enable to strong MEM switch enable. Default is 5 for ~500ns"]
            #[inline(always)]
            pub fn mem_count_load(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                PwrUpDelay_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    PwrUpDelay_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PwrUpDelay {
            #[inline(always)]
            fn default() -> PwrUpDelay {
                <crate::RegValueT<PwrUpDelay_SPEC> as RegisterValue<_>>::new(5)
            }
        }
    }
}
