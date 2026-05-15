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
#[doc = r"Cryptography component"]
unsafe impl ::core::marker::Send for super::Crypto {}
unsafe impl ::core::marker::Sync for super::Crypto {}
impl super::Crypto {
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

    #[doc = "SRAM power control"]
    #[inline(always)]
    pub const fn ram_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::RamPwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RamPwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "SRAM power delay control"]
    #[inline(always)]
    pub const fn ram_pwr_delay_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::RamPwrDelayCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RamPwrDelayCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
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
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Error status 0"]
    #[inline(always)]
    pub const fn error_status0(
        &self,
    ) -> &'static crate::common::Reg<self::ErrorStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ErrorStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Error status 1"]
    #[inline(always)]
    pub const fn error_status1(
        &self,
    ) -> &'static crate::common::Reg<self::ErrorStatus1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ErrorStatus1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Interrupt register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<self::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "Interrupt set register"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "Interrupt mask register"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "Interrupt masked register"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "Pseudo random LFSR control 0"]
    #[inline(always)]
    pub const fn pr_lfsr_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::PrLfsrCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PrLfsrCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Pseudo random LFSR control 1"]
    #[inline(always)]
    pub const fn pr_lfsr_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::PrLfsrCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PrLfsrCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(516usize),
            )
        }
    }

    #[doc = "Pseudo random LFSR control 2"]
    #[inline(always)]
    pub const fn pr_lfsr_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PrLfsrCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PrLfsrCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "Pseudo random maximum control"]
    #[inline(always)]
    pub const fn pr_max_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PrMaxCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PrMaxCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(524usize),
            )
        }
    }

    #[doc = "Pseudo random command"]
    #[inline(always)]
    pub const fn pr_cmd(&self) -> &'static crate::common::Reg<self::PrCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PrCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(528usize),
            )
        }
    }

    #[doc = "Pseudo random result"]
    #[inline(always)]
    pub const fn pr_result(
        &self,
    ) -> &'static crate::common::Reg<self::PrResult_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PrResult_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(536usize),
            )
        }
    }

    #[doc = "True random control 0"]
    #[inline(always)]
    pub const fn tr_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::TrCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(640usize),
            )
        }
    }

    #[doc = "True random control 1"]
    #[inline(always)]
    pub const fn tr_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::TrCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(644usize),
            )
        }
    }

    #[doc = "True random control 2"]
    #[inline(always)]
    pub const fn tr_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::TrCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(648usize),
            )
        }
    }

    #[doc = "True random status"]
    #[inline(always)]
    pub const fn tr_status(
        &self,
    ) -> &'static crate::common::Reg<self::TrStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(652usize),
            )
        }
    }

    #[doc = "True random command"]
    #[inline(always)]
    pub const fn tr_cmd(&self) -> &'static crate::common::Reg<self::TrCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(656usize),
            )
        }
    }

    #[doc = "True random result"]
    #[inline(always)]
    pub const fn tr_result(
        &self,
    ) -> &'static crate::common::Reg<self::TrResult_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrResult_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(664usize),
            )
        }
    }

    #[doc = "True random GARO control"]
    #[inline(always)]
    pub const fn tr_garo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrGaroCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrGaroCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(672usize),
            )
        }
    }

    #[doc = "True random FIRO control"]
    #[inline(always)]
    pub const fn tr_firo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrFiroCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrFiroCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(676usize),
            )
        }
    }

    #[doc = "True random monitor control"]
    #[inline(always)]
    pub const fn tr_mon_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrMonCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(704usize),
            )
        }
    }

    #[doc = "True random monitor command"]
    #[inline(always)]
    pub const fn tr_mon_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrMonCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(712usize),
            )
        }
    }

    #[doc = "True random monitor RC control"]
    #[inline(always)]
    pub const fn tr_mon_rc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonRcCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrMonRcCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(720usize),
            )
        }
    }

    #[doc = "True random monitor RC status 0"]
    #[inline(always)]
    pub const fn tr_mon_rc_status0(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonRcStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrMonRcStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(728usize),
            )
        }
    }

    #[doc = "True random monitor RC status 1"]
    #[inline(always)]
    pub const fn tr_mon_rc_status1(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonRcStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrMonRcStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(732usize),
            )
        }
    }

    #[doc = "True random monitor AP control"]
    #[inline(always)]
    pub const fn tr_mon_ap_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonApCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrMonApCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(736usize),
            )
        }
    }

    #[doc = "True random monitor AP status 0"]
    #[inline(always)]
    pub const fn tr_mon_ap_status0(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonApStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrMonApStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(744usize),
            )
        }
    }

    #[doc = "True random monitor AP status 1"]
    #[inline(always)]
    pub const fn tr_mon_ap_status1(
        &self,
    ) -> &'static crate::common::Reg<self::TrMonApStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrMonApStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(748usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "Instruction FIFO control"]
    #[inline(always)]
    pub const fn instr_ff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::InstrFfCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::InstrFfCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4160usize),
            )
        }
    }

    #[doc = "Instruction FIFO status"]
    #[inline(always)]
    pub const fn instr_ff_status(
        &self,
    ) -> &'static crate::common::Reg<self::InstrFfStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::InstrFfStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4164usize),
            )
        }
    }

    #[doc = "Instruction FIFO write"]
    #[inline(always)]
    pub const fn instr_ff_wr(
        &self,
    ) -> &'static crate::common::Reg<self::InstrFfWr_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::InstrFfWr_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(4168usize),
            )
        }
    }

    #[doc = "Load 0 FIFO status"]
    #[inline(always)]
    pub const fn load0_ff_status(
        &self,
    ) -> &'static crate::common::Reg<self::Load0FfStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Load0FfStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4288usize),
            )
        }
    }

    #[doc = "Load 1 FIFO status"]
    #[inline(always)]
    pub const fn load1_ff_status(
        &self,
    ) -> &'static crate::common::Reg<self::Load1FfStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Load1FfStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4304usize),
            )
        }
    }

    #[doc = "Store FIFO status"]
    #[inline(always)]
    pub const fn store_ff_status(
        &self,
    ) -> &'static crate::common::Reg<self::StoreFfStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::StoreFfStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4336usize),
            )
        }
    }

    #[doc = "AES control"]
    #[inline(always)]
    pub const fn aes_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::AesCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AesCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4352usize),
            )
        }
    }

    #[doc = "Result"]
    #[inline(always)]
    pub const fn result(
        &self,
    ) -> &'static crate::common::Reg<self::Result_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Result_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4480usize),
            )
        }
    }

    #[doc = "CRC control"]
    #[inline(always)]
    pub const fn crc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::CrcCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CrcCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5120usize),
            )
        }
    }

    #[doc = "CRC data control"]
    #[inline(always)]
    pub const fn crc_data_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::CrcDataCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CrcDataCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5136usize),
            )
        }
    }

    #[doc = "CRC polynomial control"]
    #[inline(always)]
    pub const fn crc_pol_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::CrcPolCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CrcPolCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5152usize),
            )
        }
    }

    #[doc = "CRC remainder control"]
    #[inline(always)]
    pub const fn crc_rem_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::CrcRemCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CrcRemCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5184usize),
            )
        }
    }

    #[doc = "CRC remainder result"]
    #[inline(always)]
    pub const fn crc_rem_result(
        &self,
    ) -> &'static crate::common::Reg<self::CrcRemResult_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::CrcRemResult_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5192usize),
            )
        }
    }

    #[doc = "Vector unit control 0"]
    #[inline(always)]
    pub const fn vu_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::VuCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VuCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5248usize),
            )
        }
    }

    #[doc = "Vector unit control 1"]
    #[inline(always)]
    pub const fn vu_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::VuCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VuCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5252usize),
            )
        }
    }

    #[doc = "Vector unit control 2"]
    #[inline(always)]
    pub const fn vu_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::VuCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VuCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5256usize),
            )
        }
    }

    #[doc = "Vector unit status"]
    #[inline(always)]
    pub const fn vu_status(
        &self,
    ) -> &'static crate::common::Reg<self::VuStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::VuStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5264usize),
            )
        }
    }

    #[doc = "Vector unit register-file"]
    #[inline(always)]
    pub const fn vu_rf_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::VuRfData_SPEC, crate::common::R>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x14c0usize))
        }
    }

    #[doc = "Device key address 0 control"]
    #[inline(always)]
    pub const fn dev_key_addr0_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyAddr0Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DevKeyAddr0Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "Device key address 0"]
    #[inline(always)]
    pub const fn dev_key_addr0(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyAddr0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DevKeyAddr0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8196usize),
            )
        }
    }

    #[doc = "Device key address 1 control"]
    #[inline(always)]
    pub const fn dev_key_addr1_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyAddr1Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DevKeyAddr1Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8224usize),
            )
        }
    }

    #[doc = "Device key address 1 control"]
    #[inline(always)]
    pub const fn dev_key_addr1(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyAddr1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DevKeyAddr1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8228usize),
            )
        }
    }

    #[doc = "Device key status"]
    #[inline(always)]
    pub const fn dev_key_status(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DevKeyStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8320usize),
            )
        }
    }

    #[doc = "Device key control 0"]
    #[inline(always)]
    pub const fn dev_key_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DevKeyCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8448usize),
            )
        }
    }

    #[doc = "Device key control 1"]
    #[inline(always)]
    pub const fn dev_key_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::DevKeyCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DevKeyCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8480usize),
            )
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
    #[doc = "User/privileged access control:\n\'0\': user mode.\n\'1\': privileged mode.\n\nThis field is set with the user/privileged access control of the transaction that writes this register; i.e. the access control is inherited from the write transaction and not specified by the transaction write data.\n\nAll IP master transactions use the P field for the user/privileged access control (\'hprot\\[1\\]\')."]
    #[inline(always)]
    pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Secure/on-secure access control:\n\'0\': secure.\n\'1\': non-secure.\n\nThis field is set with the secure/non-secure access control of the transaction that writes this register; i.e. the access control is inherited from the write transaction and not specified by the transaction write data.\n\nAll IP master transactions use the NS field for the secure/non-secure access control (\'hprot\\[4\\]\')."]
    #[inline(always)]
    pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Protection context.\n\nThis field is set with the protection context of the transaction that writes this register; i.e. the context is inherited from the write transaction and not specified by the transaction write data.\n\nAll IP master transactions use the PC field for the protection context. There is one exception: the LOAD_DEV_KEY instruction IP master transactions are always performed with protection context \'0\'."]
    #[inline(always)]
    pub fn pc(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable ECC checking:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn ecc_en(self) -> crate::common::RegisterFieldBool<16, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable parity injection for SRAM.\nWhen \'1\', the parity (ECC_CTL.PARITY) is used when a full 32-bit write is done to the ECC_CTL.WORD_ADDR word address of the SRAM."]
    #[inline(always)]
    pub fn ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "IP enable:\n\'0\': Disabled. All non-retention registers (command and status registers, instruct FIFO, internal component state machines) are reset to their default value when the IP is disabled. All retention registers retain their value when the IP is disabled.\n\'1\': Enabled. When the  IP is enabled, the IP register buffer is set to \'0\'."]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterField<
        31,
        0x1,
        1,
        0,
        ctl::Enabled,
        ctl::Enabled,
        Ctl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            31,
            0x1,
            1,
            0,
            ctl::Enabled,
            ctl::Enabled,
            Ctl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(65538)
    }
}
pub mod ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Enabled_SPEC;
    pub type Enabled = crate::EnumBitfieldStruct<u8, Enabled_SPEC>;
    impl Enabled {
        #[doc = "N/A"]
        pub const DISABLED: Self = Self::new(0);

        #[doc = "N/A"]
        pub const ENABLED: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RamPwrCtl_SPEC;
impl crate::sealed::RegSpec for RamPwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power control"]
pub type RamPwrCtl = crate::RegValueT<RamPwrCtl_SPEC>;

impl RamPwrCtl {
    #[doc = "Set power mode for memory buffer SRAM."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ram_pwr_ctl::PwrMode,
        ram_pwr_ctl::PwrMode,
        RamPwrCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ram_pwr_ctl::PwrMode,
            ram_pwr_ctl::PwrMode,
            RamPwrCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RamPwrCtl {
    #[inline(always)]
    fn default() -> RamPwrCtl {
        <crate::RegValueT<RamPwrCtl_SPEC> as RegisterValue<_>>::new(3)
    }
}
pub mod ram_pwr_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "Turn OFF the SRAM. This will turn OFF both array and periphery power of the SRAM and SRAM memory contents are lost."]
        pub const OFF: Self = Self::new(0);

        #[doc = "undefined"]
        pub const RSVD: Self = Self::new(1);

        #[doc = "Keep SRAM in Retained mode. This will turn OFF the SRAM periphery power, but array power is ON to retain memory contents.\nThe SRAM contents will be retained in DeepSleep/DeepSleep-RAM system power mode."]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "Enable SRAM for regular operation. \nThe SRAM contents will be retained in DeepSleep/DeepSleep-RAM system power mode."]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RamPwrDelayCtl_SPEC;
impl crate::sealed::RegSpec for RamPwrDelayCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power delay control"]
pub type RamPwrDelayCtl = crate::RegValueT<RamPwrDelayCtl_SPEC>;

impl RamPwrDelayCtl {
    #[doc = "Number clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn up(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        RamPwrDelayCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            RamPwrDelayCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RamPwrDelayCtl {
    #[inline(always)]
    fn default() -> RamPwrDelayCtl {
        <crate::RegValueT<RamPwrDelayCtl_SPEC> as RegisterValue<_>>::new(150)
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
    #[doc = "Specifies the word address where the parity is injected.\n- On a 32-bit write access to this SRAM address and when CTL.ECC_INJ_EN bit is \'1\', the parity (PARITY) is injected."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<0, 0x1fff, 1, 0, u16, u16, EccCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1fff,1,0,u16,u16,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECC parity to use for ECC error injection at address WORD_ADDR."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<25, 0x7f, 1, 0, u8, u8, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<25,0x7f,1,0,u8,u8,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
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
pub struct ErrorStatus0_SPEC;
impl crate::sealed::RegSpec for ErrorStatus0_SPEC {
    type DataType = u32;
}

#[doc = "Error status 0"]
pub type ErrorStatus0 = crate::RegValueT<ErrorStatus0_SPEC>;

impl ErrorStatus0 {
    #[doc = "Specifies error description information.\n- For INSTR_OPC_ERROR/ INSTR_CC_ERROR/ INSTR_DEV_KEY_ERROR:\n  - Violating instruction (from instruction FIFO).\n- For BUS_ERROR:\n  - Violating transfer, address."]
    #[inline(always)]
    pub fn data32(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        ErrorStatus0_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ErrorStatus0_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ErrorStatus0 {
    #[inline(always)]
    fn default() -> ErrorStatus0 {
        <crate::RegValueT<ErrorStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ErrorStatus1_SPEC;
impl crate::sealed::RegSpec for ErrorStatus1_SPEC {
    type DataType = u32;
}

#[doc = "Error status 1"]
pub type ErrorStatus1 = crate::RegValueT<ErrorStatus1_SPEC>;

impl ErrorStatus1 {
    #[doc = "Specifies error description information.\n- For BUS_ERROR:\n  - Violating transfer, read attribute (DATA\\[0\\]).\n  - Violating transfer, size attribute (DATA\\[5:4\\]). \'0\': 8-bit transfer, \'1\': 16 bits transfer, \'2\': 32-bit transfer."]
    #[inline(always)]
    pub fn data24(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffff,
        1,
        0,
        u32,
        u32,
        ErrorStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            ErrorStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Error source:\n\'0\': INSTR_OPC_ERROR (instruction FIFO decoder error).\n\'1\': INSTR_CC_ERROR (instruction FIFO decoder, VU CC error).\n\'2\': BUS_ERROR (bus master interface AHB-Lite bus error).\n\'3\': TR_AP_DETECT_ERROR.\n\'4\': TR_RC_DETECT_ERROR.\n\'5\': INSTR_DEV_KEY_ERROR.\n\'6\'-\'7\': Undefined."]
    #[inline(always)]
    pub fn idx(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, ErrorStatus1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,ErrorStatus1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Specifies if ERROR_STATUS0 and ERROR_STATUS1 specify valid error information. No new error information is captured as long as VALID is \'1\'; i.e. the error information of the first detected error is NOT overwritten."]
    #[inline(always)]
    pub fn valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ErrorStatus1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ErrorStatus1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ErrorStatus1 {
    #[inline(always)]
    fn default() -> ErrorStatus1 {
        <crate::RegValueT<ErrorStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intr_SPEC;
impl crate::sealed::RegSpec for Intr_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt register"]
pub type Intr = crate::RegValueT<Intr_SPEC>;

impl Intr {
    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the instruction FIFO event is activated."]
    #[inline(always)]
    pub fn instr_ff_level(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the instruction FIFO overflows (an attempt is made to write to a full FIFO)."]
    #[inline(always)]
    pub fn instr_ff_overflow(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the true random number generator is initialized."]
    #[inline(always)]
    pub fn tr_initialized(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the true random number generator has generated a data value of the specified bit size."]
    #[inline(always)]
    pub fn tr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the pseudo random number generator has generated a data value."]
    #[inline(always)]
    pub fn pr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the instruction decoder encounters an instruction with a non-defined operation code (opcode). \n\nWhen the interrupt cause is activated, HW sets INSTR_FF_CTL.CLEAR to \'1\'."]
    #[inline(always)]
    pub fn instr_opc_error(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the instruction decoder encounters an instruction with a non-defined condition code. This error is only generated for VU instructions. \n\nWhen the interrupt cause is activated, HW sets INSTR_FF_CTL.CLEAR to \'1\'."]
    #[inline(always)]
    pub fn instr_cc_error(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when a AHB-Lite bus error is observed on the AHB-Lite master interface. \n\nWhen the interrupt cause is activated, HW sets INSTR_FF_CTL.CLEAR to \'1\'."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the true random number generator monitor adaptive proportion test detects a repetition of a specific bit value."]
    #[inline(always)]
    pub fn tr_ap_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the true random number generator monitor adaptive proportion test detects a disproportionate occurrence of a specific bit value."]
    #[inline(always)]
    pub fn tr_rc_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the LOAD_DEV_KEY instruction tries to load a device key whose DEV_KEY_ADDR_CTL.VALID or DEV_KEY_CTL.ALLOWED is set to \'0\'."]
    #[inline(always)]
    pub fn instr_dev_key_error(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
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
pub struct IntrSet_SPEC;
impl crate::sealed::RegSpec for IntrSet_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt set register"]
pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

impl IntrSet {
    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_ff_level(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_ff_overflow(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_initialized(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn pr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_opc_error(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_cc_error(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_ap_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_rc_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_dev_key_error(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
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
pub struct IntrMask_SPEC;
impl crate::sealed::RegSpec for IntrMask_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt mask register"]
pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

impl IntrMask {
    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_ff_level(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_ff_overflow(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_initialized(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn pr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_opc_error(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_cc_error(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_ap_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn tr_rc_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn instr_dev_key_error(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "Interrupt masked register"]
pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

impl IntrMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn instr_ff_level(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn instr_ff_overflow(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn tr_initialized(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn tr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn pr_data_available(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn instr_opc_error(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn instr_cc_error(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<18,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn tr_ap_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<19,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn tr_rc_detect_error(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn instr_dev_key_error(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
pub struct PrLfsrCtl0_SPEC;
impl crate::sealed::RegSpec for PrLfsrCtl0_SPEC {
    type DataType = u32;
}

#[doc = "Pseudo random LFSR control 0"]
pub type PrLfsrCtl0 = crate::RegValueT<PrLfsrCtl0_SPEC>;

impl PrLfsrCtl0 {
    #[doc = "State of a 32-bit Linear Feedback Shift Registers (LFSR) that is used to generate a pseudo random bit sequence. This register needs to be initialized by SW. The initialization value should be different from \'0\'.\n\nThe three PR_LFSR_CTL registers represents the state of a 32-bit, 31-bit and 29-bit LFSR. Individually, these LFSRs generate a pseudo random bit sequence that repeats itself after (2^32)-1, (2^31)-1 and (2^29)-1 bits. The numbers (2^32)-1, (2^31)-1 and (2^29)-1 are relatively prime (their greatest common denominator is \'1\'). The three bit sequence are combined (XOR\'d) into a single bitstream to create a pseudo random bit sequence that repeats itself after ((2^32)-1) * ((2^31)-1) * ((2*29)-1) bits.\n\nThe following polynomials are used:\n- 32-bit irreducible polynomial: x^32+x^30+x^26+x^25+1.\n- 31-bit irreducible polynomial: x^31+x^28+1.\n- 29-bit irreducible polynomial: x^29+x^27+1."]
    #[inline(always)]
    pub fn lfsr32(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        PrLfsrCtl0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PrLfsrCtl0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PrLfsrCtl0 {
    #[inline(always)]
    fn default() -> PrLfsrCtl0 {
        <crate::RegValueT<PrLfsrCtl0_SPEC> as RegisterValue<_>>::new(3633683401)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PrLfsrCtl1_SPEC;
impl crate::sealed::RegSpec for PrLfsrCtl1_SPEC {
    type DataType = u32;
}

#[doc = "Pseudo random LFSR control 1"]
pub type PrLfsrCtl1 = crate::RegValueT<PrLfsrCtl1_SPEC>;

impl PrLfsrCtl1 {
    #[doc = "State of a 31-bit Linear Feedback Shift Registers (LFSR) that is used to generate a pseudo random bit sequence. See PR_LFSR_CTL0."]
    #[inline(always)]
    pub fn lfsr31(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7fffffff,
        1,
        0,
        u32,
        u32,
        PrLfsrCtl1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7fffffff,
            1,
            0,
            u32,
            u32,
            PrLfsrCtl1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PrLfsrCtl1 {
    #[inline(always)]
    fn default() -> PrLfsrCtl1 {
        <crate::RegValueT<PrLfsrCtl1_SPEC> as RegisterValue<_>>::new(733549048)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PrLfsrCtl2_SPEC;
impl crate::sealed::RegSpec for PrLfsrCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Pseudo random LFSR control 2"]
pub type PrLfsrCtl2 = crate::RegValueT<PrLfsrCtl2_SPEC>;

impl PrLfsrCtl2 {
    #[doc = "State of a 29-bit Linear Feedback Shift Registers (LFSR) that is used to generate a pseudo random bit sequence. See PR_LFSR_CTL0."]
    #[inline(always)]
    pub fn lfsr29(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1fffffff,
        1,
        0,
        u32,
        u32,
        PrLfsrCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1fffffff,
            1,
            0,
            u32,
            u32,
            PrLfsrCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PrLfsrCtl2 {
    #[inline(always)]
    fn default() -> PrLfsrCtl2 {
        <crate::RegValueT<PrLfsrCtl2_SPEC> as RegisterValue<_>>::new(101462455)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PrMaxCtl_SPEC;
impl crate::sealed::RegSpec for PrMaxCtl_SPEC {
    type DataType = u32;
}

#[doc = "Pseudo random maximum control"]
pub type PrMaxCtl = crate::RegValueT<PrMaxCtl_SPEC>;

impl PrMaxCtl {
    #[doc = "Maximum value of to be generated random number"]
    #[inline(always)]
    pub fn data32(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PrMaxCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PrMaxCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PrMaxCtl {
    #[inline(always)]
    fn default() -> PrMaxCtl {
        <crate::RegValueT<PrMaxCtl_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PrCmd_SPEC;
impl crate::sealed::RegSpec for PrCmd_SPEC {
    type DataType = u32;
}

#[doc = "Pseudo random command"]
pub type PrCmd = crate::RegValueT<PrCmd_SPEC>;

impl PrCmd {
    #[doc = "Pseudo random command. On a generated number, HW sets this field to \'0\' and sets INTR.PR_DATA_AVAILABLE to \'1."]
    #[inline(always)]
    pub fn start(self) -> crate::common::RegisterFieldBool<0, 1, 0, PrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, PrCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for PrCmd {
    #[inline(always)]
    fn default() -> PrCmd {
        <crate::RegValueT<PrCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PrResult_SPEC;
impl crate::sealed::RegSpec for PrResult_SPEC {
    type DataType = u32;
}

#[doc = "Pseudo random result"]
pub type PrResult = crate::RegValueT<PrResult_SPEC>;

impl PrResult {
    #[doc = "Result of a pseudo random number generation operation. The resulting value DATA is in the range \\[0, PR_MAX_CTL.DATA32\\]. The PR_DATA_AVAILABLE interrupt cause is activated when the number is generated.\n\nNote that SW can write this field. This functionality can be used prevent information leakage."]
    #[inline(always)]
    pub fn data32(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PrResult_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PrResult_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PrResult {
    #[inline(always)]
    fn default() -> PrResult {
        <crate::RegValueT<PrResult_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrCtl0_SPEC;
impl crate::sealed::RegSpec for TrCtl0_SPEC {
    type DataType = u32;
}

#[doc = "True random control 0"]
pub type TrCtl0 = crate::RegValueT<TrCtl0_SPEC>;

impl TrCtl0 {
    #[doc = "Specifies the clock divider that is used to sample oscillator data. This clock divider is wrt. \'clk_sys\'.\n\'0\': sample clock is \'clk_sys\'.\n\'1\': sample clock is \'clk_sys\'/2.\n...\n\'255\': sample clock is \'clk_sys\'/256."]
    #[inline(always)]
    pub fn sample_clock_div(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the clock divider that is used to produce reduced bits. \n\'0\': 1 reduced bit is produced for each sample.\n\'1\': 1 reduced bit is produced for each 2 samples.\n...\n\'255\': 1 reduced bit is produced for each 256 samples.\n\nThe reduced bits are considered random bits and shifted into TR_RESULT0.DATA32."]
    #[inline(always)]
    pub fn red_clock_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TrCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,TrCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies an initialization delay: number of removed/dropped samples before reduced bits are generated. This field should be programmed in the range \\[1, 255\\]. After starting the oscillators, at least the first 2 samples should be removed/dropped to clear the state of internal synchronizers. In addition, it is advised to drop at least the second 2 samples from the oscillators (to circumvent the semi-predictable oscillator startup behavior). This result in the default field value of \'3\'. Field encoding is as follows:\n\'0\': 1 sample is dropped.\n\'1\': 2 samples are dropped.\n...\n\'255\': 256 samples are dropped.\n\nThe TR_INITIALIZED interrupt cause is set to \'1\', when the initialization delay is passed."]
    #[inline(always)]
    pub fn init_delay(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TrCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,TrCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if the \'von Neumann corrector\' is disabled or enabled:\n\'0\': disabled.\n\'1\': enabled.\nThe \'von Neumann corrector\' post-processes the reduced bits to remove a \'0\' or \'1\' bias. The corrector operates on reduced bit pairs (\'oldest bit, newest bit\'):\n\'00\': no bit is produced.\n\'01\': \'0\' bit is produced (oldest bit).\n\'10\': \'1\' bit is produced (oldest bit).\n\'11\': no bit is produced.\nNote that the corrector produces bits at a random pace and at a frequency that is 1/4 of the reduced bit frequency (reduced bits are processed in pairs, and half of the pairs do NOT produce a bit)."]
    #[inline(always)]
    pub fn von_neumann_corr(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, TrCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, TrCtl0_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if TRNG functionality is stopped on an adaptive proportion test detection (when HW sets INTR.TR_AP_DETECT to \'1\'):\n\'0\': Functionality is NOT stopped.\n\'1\': Functionality is stopped (TR_CTL1 fields are set to \'0\' by HW)."]
    #[inline(always)]
    pub fn stop_on_ap_detect(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, TrCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, TrCtl0_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if TRNG functionality is stopped on a repetition count test detection (when HW sets INTR.TR_RC_DETECT to \'1\'):\n\'0\': Functionality is NOT stopped.\n\'1\': Functionality is stopped (TR_CTL1 fields are set to \'0\' by HW)."]
    #[inline(always)]
    pub fn stop_on_rc_detect(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, TrCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29, 1, 0, TrCtl0_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrCtl0 {
    #[inline(always)]
    fn default() -> TrCtl0 {
        <crate::RegValueT<TrCtl0_SPEC> as RegisterValue<_>>::new(196608)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrCtl1_SPEC;
impl crate::sealed::RegSpec for TrCtl1_SPEC {
    type DataType = u32;
}

#[doc = "True random control 1"]
pub type TrCtl1 = crate::RegValueT<TrCtl1_SPEC>;

impl TrCtl1 {
    #[doc = "FW sets this field to \'1\' to enable the ring oscillator with 11 inverters."]
    #[inline(always)]
    pub fn ro11_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the ring oscillator with 15 inverters."]
    #[inline(always)]
    pub fn ro15_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, TrCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, TrCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the fixed Galois ring oscillator with 15 inverters."]
    #[inline(always)]
    pub fn garo15_en(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, TrCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, TrCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the programmable Galois ring oscillator with up to 31 inverters. The TR_GARO_CTL register specifies the programmable polynomial."]
    #[inline(always)]
    pub fn garo31_en(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, TrCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, TrCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the fixed Fibonacci ring oscillator with 15 inverters."]
    #[inline(always)]
    pub fn firo15_en(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, TrCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, TrCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the programmable Fibonacci ring oscillator with up to 31 inverters. The TR_FIRO_CTL register specifies the programmable polynomial."]
    #[inline(always)]
    pub fn firo31_en(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, TrCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, TrCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrCtl1 {
    #[inline(always)]
    fn default() -> TrCtl1 {
        <crate::RegValueT<TrCtl1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrCtl2_SPEC;
impl crate::sealed::RegSpec for TrCtl2_SPEC {
    type DataType = u32;
}

#[doc = "True random control 2"]
pub type TrCtl2 = crate::RegValueT<TrCtl2_SPEC>;

impl TrCtl2 {
    #[doc = "Bit size of generated random number in TR_RESULT. Legal range is in \\[0, 32\\]."]
    #[inline(always)]
    pub fn size(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, TrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,TrCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrCtl2 {
    #[inline(always)]
    fn default() -> TrCtl2 {
        <crate::RegValueT<TrCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrStatus_SPEC;
impl crate::sealed::RegSpec for TrStatus_SPEC {
    type DataType = u32;
}

#[doc = "True random status"]
pub type TrStatus = crate::RegValueT<TrStatus_SPEC>;

impl TrStatus {
    #[doc = "Reflects the state of the true random number generator:\n\'0\': Not initialized (TR_CTL0.INIT_DELAY has NOT passed).\n\'1\': Initialized (TR_CTL0.INIT_DELAY has passed)."]
    #[inline(always)]
    pub fn initialized(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrStatus {
    #[inline(always)]
    fn default() -> TrStatus {
        <crate::RegValueT<TrStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrCmd_SPEC;
impl crate::sealed::RegSpec for TrCmd_SPEC {
    type DataType = u32;
}

#[doc = "True random command"]
pub type TrCmd = crate::RegValueT<TrCmd_SPEC>;

impl TrCmd {
    #[doc = "True random command. On completion of the command, HW sets this field to \'0\' and sets INTR.TR_DATA_AVAILABLE to \'1 when:\n- A random number is generated in TR_RESULT.\n- All ring oscillators are off (per TR_CTL1).\n- A repetition count (RC) or adaptive proportion (AP) error is detected during the random number generation (INTR.TR_RC/AP_DETECT_ERROR). \n\nNote: On completion of the command, SW should check TR_CTL1 and INTR.TR_RC/AP_DETECT_ERROR to ensure that no unexpected error occurred during random number generation."]
    #[inline(always)]
    pub fn start(self) -> crate::common::RegisterFieldBool<0, 1, 0, TrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrCmd {
    #[inline(always)]
    fn default() -> TrCmd {
        <crate::RegValueT<TrCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrResult_SPEC;
impl crate::sealed::RegSpec for TrResult_SPEC {
    type DataType = u32;
}

#[doc = "True random result"]
pub type TrResult = crate::RegValueT<TrResult_SPEC>;

impl TrResult {
    #[doc = "Generated true random number. HW generates the number in the least significant bit positions (TR_CTL2.SIZE) of this field. The TR_DATA_AVAILABLE interrupt cause is activated when the number is generated.\n\nNote that SW can write this field. This functionality can be used prevent information leakage."]
    #[inline(always)]
    pub fn data32(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, TrResult_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrResult_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrResult {
    #[inline(always)]
    fn default() -> TrResult {
        <crate::RegValueT<TrResult_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrGaroCtl_SPEC;
impl crate::sealed::RegSpec for TrGaroCtl_SPEC {
    type DataType = u32;
}

#[doc = "True random GARO control"]
pub type TrGaroCtl = crate::RegValueT<TrGaroCtl_SPEC>;

impl TrGaroCtl {
    #[doc = "Polynomial for programmable Galois ring oscillator. The polynomial is represented WITHOUT the high order bit (this bit is always assumed \'1\'). The polynomial should be aligned such that the more significant bits (bit 30 and down) contain the polynomial and the less significant bits (bit 0 and up) contain padding \'0\'s."]
    #[inline(always)]
    pub fn polynomial31(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7fffffff,
        1,
        0,
        u32,
        u32,
        TrGaroCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7fffffff,
            1,
            0,
            u32,
            u32,
            TrGaroCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrGaroCtl {
    #[inline(always)]
    fn default() -> TrGaroCtl {
        <crate::RegValueT<TrGaroCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrFiroCtl_SPEC;
impl crate::sealed::RegSpec for TrFiroCtl_SPEC {
    type DataType = u32;
}

#[doc = "True random FIRO control"]
pub type TrFiroCtl = crate::RegValueT<TrFiroCtl_SPEC>;

impl TrFiroCtl {
    #[doc = "Polynomial for programmable Fibonacci ring oscillator. The polynomial is represented WITHOUT the high order bit (this bit is always assumed \'1\'). The polynomial should be aligned such that the more significant bits (bit 30 and down) contain the polynomial and the less significant bits (bit 0 and up) contain padding \'0\'s."]
    #[inline(always)]
    pub fn polynomial31(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7fffffff,
        1,
        0,
        u32,
        u32,
        TrFiroCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7fffffff,
            1,
            0,
            u32,
            u32,
            TrFiroCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrFiroCtl {
    #[inline(always)]
    fn default() -> TrFiroCtl {
        <crate::RegValueT<TrFiroCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonCtl_SPEC;
impl crate::sealed::RegSpec for TrMonCtl_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor control"]
pub type TrMonCtl = crate::RegValueT<TrMonCtl_SPEC>;

impl TrMonCtl {
    #[doc = "Selection of the bitstream:\n\'0\': DAS bitstream.\n\'1\': RED bitstream.\n\'2\': TR bitstream.\n\'3\': Undefined."]
    #[inline(always)]
    pub fn bitstream_sel(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, TrMonCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,TrMonCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrMonCtl {
    #[inline(always)]
    fn default() -> TrMonCtl {
        <crate::RegValueT<TrMonCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonCmd_SPEC;
impl crate::sealed::RegSpec for TrMonCmd_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor command"]
pub type TrMonCmd = crate::RegValueT<TrMonCmd_SPEC>;

impl TrMonCmd {
    #[doc = "Adaptive proportion (AP) test enable:\n\'0\': Stopped.\n\'1\': Started.\n\nOn a AP detection, HW sets this field to \'0\' and sets INTR.TR_AP_DETECT to \'1."]
    #[inline(always)]
    pub fn start_ap(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrMonCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrMonCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Repetition count (RC) test enable:\n\'0\': Disabled.\n\'1\': Enabled.\n\nOn a RC detection, HW sets this field to \'0\' and sets INTR.TR_RC_DETECT to \'1."]
    #[inline(always)]
    pub fn start_rc(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, TrMonCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, TrMonCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrMonCmd {
    #[inline(always)]
    fn default() -> TrMonCmd {
        <crate::RegValueT<TrMonCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonRcCtl_SPEC;
impl crate::sealed::RegSpec for TrMonRcCtl_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor RC control"]
pub type TrMonRcCtl = crate::RegValueT<TrMonRcCtl_SPEC>;

impl TrMonRcCtl {
    #[doc = "Cutoff count (legal range is \\[1, 255\\]):\n\'0\': Illegal.\n\'1\': 1 repetition.\n...\n\'255\': 255 repetitions."]
    #[inline(always)]
    pub fn cutoff_count8(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrMonRcCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrMonRcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrMonRcCtl {
    #[inline(always)]
    fn default() -> TrMonRcCtl {
        <crate::RegValueT<TrMonRcCtl_SPEC> as RegisterValue<_>>::new(255)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonRcStatus0_SPEC;
impl crate::sealed::RegSpec for TrMonRcStatus0_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor RC status 0"]
pub type TrMonRcStatus0 = crate::RegValueT<TrMonRcStatus0_SPEC>;

impl TrMonRcStatus0 {
    #[doc = "Current active bit value:\n\'0\': \'0\'.\n\'1\': \'1\'.\n\nThis field is only valid when TR_MON_RC_STATUS1.REP_COUNT is NOT equal to \'0\'."]
    #[inline(always)]
    pub fn bit(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrMonRcStatus0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,TrMonRcStatus0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrMonRcStatus0 {
    #[inline(always)]
    fn default() -> TrMonRcStatus0 {
        <crate::RegValueT<TrMonRcStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonRcStatus1_SPEC;
impl crate::sealed::RegSpec for TrMonRcStatus1_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor RC status 1"]
pub type TrMonRcStatus1 = crate::RegValueT<TrMonRcStatus1_SPEC>;

impl TrMonRcStatus1 {
    #[doc = "Number of repetitions of the current active bit counter:\n\'0\': 0 repetitions.\n...\n\'255\': 255 repetitions."]
    #[inline(always)]
    pub fn rep_count(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrMonRcStatus1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrMonRcStatus1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrMonRcStatus1 {
    #[inline(always)]
    fn default() -> TrMonRcStatus1 {
        <crate::RegValueT<TrMonRcStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonApCtl_SPEC;
impl crate::sealed::RegSpec for TrMonApCtl_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor AP control"]
pub type TrMonApCtl = crate::RegValueT<TrMonApCtl_SPEC>;

impl TrMonApCtl {
    #[doc = "Cutoff count (legal range is \\[1, 65535\\]).\n\'0\': Illegal.\n\'1\': 1 occurrence.\n...\n\'65535\': 65535 occurrences."]
    #[inline(always)]
    pub fn cutoff_count16(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TrMonApCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,TrMonApCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Window size (minus 1) :\n\'0\': 1 bit.\n...\n\'65535\': 65536 bits."]
    #[inline(always)]
    pub fn window_size(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, TrMonApCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,TrMonApCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrMonApCtl {
    #[inline(always)]
    fn default() -> TrMonApCtl {
        <crate::RegValueT<TrMonApCtl_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonApStatus0_SPEC;
impl crate::sealed::RegSpec for TrMonApStatus0_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor AP status 0"]
pub type TrMonApStatus0 = crate::RegValueT<TrMonApStatus0_SPEC>;

impl TrMonApStatus0 {
    #[doc = "Current active bit value:\n\'0\': \'0\'.\n\'1\': \'1\'.\n\nThis field is only valid when TR_MON_AP_STATUS1.OCC_COUNT is NOT equal to \'0\'."]
    #[inline(always)]
    pub fn bit(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrMonApStatus0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,TrMonApStatus0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrMonApStatus0 {
    #[inline(always)]
    fn default() -> TrMonApStatus0 {
        <crate::RegValueT<TrMonApStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrMonApStatus1_SPEC;
impl crate::sealed::RegSpec for TrMonApStatus1_SPEC {
    type DataType = u32;
}

#[doc = "True random monitor AP status 1"]
pub type TrMonApStatus1 = crate::RegValueT<TrMonApStatus1_SPEC>;

impl TrMonApStatus1 {
    #[doc = "Number of occurrences of the current active bit counter:\n\'0\': 0 occurrences\n...\n\'65535\': 65535 occurrences"]
    #[inline(always)]
    pub fn occ_count(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TrMonApStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TrMonApStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Counter to keep track of the current index in the window (counts from \'0\' to TR_MON_AP_CTL.WINDOW_SIZE to \'0\')."]
    #[inline(always)]
    pub fn window_index(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TrMonApStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TrMonApStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrMonApStatus1 {
    #[inline(always)]
    fn default() -> TrMonApStatus1 {
        <crate::RegValueT<TrMonApStatus1_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "Reflects the state of the IP:\n\'0\': Idle/no busy.\n\'1\': Busy:\n  - Instruction is pending in the instruction FIFO.\n  - Instruction is busy in a IP component (e.g. SHA1, SHA2, SHA3, DES, TDES, AES, CHACHA, ...).\n  - Store FIFO is busy.\n  - TR or PR command is busy."]
    #[inline(always)]
    pub fn busy(self) -> crate::common::RegisterFieldBool<31, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31, 1, 0, Status_SPEC, crate::common::R>::from_register(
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
pub struct InstrFfCtl_SPEC;
impl crate::sealed::RegSpec for InstrFfCtl_SPEC {
    type DataType = u32;
}

#[doc = "Instruction FIFO control"]
pub type InstrFfCtl = crate::RegValueT<InstrFfCtl_SPEC>;

impl InstrFfCtl {
    #[doc = "Event level. When the number of entries in the instruction FIFO is less than the amount of this field, an event is generated:\n- \'event\' = INSTR_FF_STATUS.USED < EVENT_LEVEL."]
    #[inline(always)]
    pub fn event_level(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, InstrFfCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,InstrFfCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When \'1\', the instruction FIFO is cleared/invalidated. Invalidation will last for as long as this field is \'1\'. If a quick clear/invalidation is required, the field should be set to \'1\' and be followed by a set to \'0\'. If a clear/invalidation is required for an extended time period, the field should be set to \'1\' during the complete time period.\n\nHW sets this field to \'1\' on when a INSTR_OPC_ERROR, INSTR_CC_ERROR or BUS_ERROR interrupt cause is activated."]
    #[inline(always)]
    pub fn clear(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, InstrFfCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,InstrFfCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This field specifies the behavior when an instruction is written to a full FIFO (INSTR_FIFO_WR MMIO register):\n\'0\': The write is ignored/dropped and the INTR.INSTR_FF_OVERFLOW interrupt cause is set to \'1\'.\n\'1\': The write is blocked, resulting in AHB-Lite wait states and the INTR.INSTR_FF_OVERFLOW interrupt cause is set to \'1\' (this cause may be masked out). The instruction is written to the FIFO as soon as a FIFO entry becomes available. The maximum time is roughly the time of the execution of the slowest/longest instruction. Note that this setting may \'lock up\' /stall the CPU. When the CPU is \'locked up\'/stalled it can not respond to any system interrupts. As a result, the interrupt latency is increased. Note that this may not be an issue if the associated CPU is only performing cryptography functionality, e.g. the CM0+ during boot time."]
    #[inline(always)]
    pub fn block(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, InstrFfCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,InstrFfCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for InstrFfCtl {
    #[inline(always)]
    fn default() -> InstrFfCtl {
        <crate::RegValueT<InstrFfCtl_SPEC> as RegisterValue<_>>::new(131072)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct InstrFfStatus_SPEC;
impl crate::sealed::RegSpec for InstrFfStatus_SPEC {
    type DataType = u32;
}

#[doc = "Instruction FIFO status"]
pub type InstrFfStatus = crate::RegValueT<InstrFfStatus_SPEC>;

impl InstrFfStatus {
    #[doc = "Number of instructions in the instruction FIFO. The value of this field ranges from 0 to 8."]
    #[inline(always)]
    pub fn used(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, InstrFfStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,InstrFfStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Instruction FIFO  event."]
    #[inline(always)]
    pub fn event(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, InstrFfStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,InstrFfStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for InstrFfStatus {
    #[inline(always)]
    fn default() -> InstrFfStatus {
        <crate::RegValueT<InstrFfStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct InstrFfWr_SPEC;
impl crate::sealed::RegSpec for InstrFfWr_SPEC {
    type DataType = u32;
}

#[doc = "Instruction FIFO write"]
pub type InstrFfWr = crate::RegValueT<InstrFfWr_SPEC>;

impl InstrFfWr {
    #[doc = "Instruction or instruction operand data that is written to the instruction FIFO."]
    #[inline(always)]
    pub fn data32(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, InstrFfWr_SPEC, crate::common::W>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            InstrFfWr_SPEC,
            crate::common::W,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for InstrFfWr {
    #[inline(always)]
    fn default() -> InstrFfWr {
        <crate::RegValueT<InstrFfWr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Load0FfStatus_SPEC;
impl crate::sealed::RegSpec for Load0FfStatus_SPEC {
    type DataType = u32;
}

#[doc = "Load 0 FIFO status"]
pub type Load0FfStatus = crate::RegValueT<Load0FfStatus_SPEC>;

impl Load0FfStatus {
    #[doc = "Number of Bytes in the FIFO. The value of this field is in the range \\[0, 19\\]."]
    #[inline(always)]
    pub fn used5(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Load0FfStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Load0FfStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Reflects the state of the FIFO:\n\'0\': FIFO load engine is idle and a new FIFO instruction can be accepted.\n\'1\': FIFO load engine is busy and NO new FIFO instruction can be accepted."]
    #[inline(always)]
    pub fn busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Load0FfStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Load0FfStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Load0FfStatus {
    #[inline(always)]
    fn default() -> Load0FfStatus {
        <crate::RegValueT<Load0FfStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Load1FfStatus_SPEC;
impl crate::sealed::RegSpec for Load1FfStatus_SPEC {
    type DataType = u32;
}

#[doc = "Load 1 FIFO status"]
pub type Load1FfStatus = crate::RegValueT<Load1FfStatus_SPEC>;

impl Load1FfStatus {
    #[doc = "See LOAD1_FF_STATUS.USED."]
    #[inline(always)]
    pub fn used5(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Load1FfStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Load1FfStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See LOAD1_FF_STATUS.BUSY."]
    #[inline(always)]
    pub fn busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Load1FfStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Load1FfStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Load1FfStatus {
    #[inline(always)]
    fn default() -> Load1FfStatus {
        <crate::RegValueT<Load1FfStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StoreFfStatus_SPEC;
impl crate::sealed::RegSpec for StoreFfStatus_SPEC {
    type DataType = u32;
}

#[doc = "Store FIFO status"]
pub type StoreFfStatus = crate::RegValueT<StoreFfStatus_SPEC>;

impl StoreFfStatus {
    #[doc = "Number of Bytes in the FIFO. The value of this field is in the range \\[0, 16\\]."]
    #[inline(always)]
    pub fn used5(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, StoreFfStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,StoreFfStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Reflects the state of the FIFO:\n\'0\': FIFO store engine is idle and a new FIFO instruction can be accepted (USED is \'0\').\n\'1\': FIFO store engine is busy and NO new FIFO instruction can be accepted."]
    #[inline(always)]
    pub fn busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, StoreFfStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,StoreFfStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for StoreFfStatus {
    #[inline(always)]
    fn default() -> StoreFfStatus {
        <crate::RegValueT<StoreFfStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AesCtl_SPEC;
impl crate::sealed::RegSpec for AesCtl_SPEC {
    type DataType = u32;
}

#[doc = "AES control"]
pub type AesCtl = crate::RegValueT<AesCtl_SPEC>;

impl AesCtl {
    #[doc = "AES key size:\n\'0\': 128-bit key, 10 rounds AES (inverse) cipher operation. \n\'1\': 192-bit key, 12 rounds AES (inverse) cipher operation. \n\'2\': 256-bit key, 14 rounds AES (inverse) cipher operation. \n\'3\': Undefined"]
    #[inline(always)]
    pub fn key_size(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        aes_ctl::KeySize,
        aes_ctl::KeySize,
        AesCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            aes_ctl::KeySize,
            aes_ctl::KeySize,
            AesCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for AesCtl {
    #[inline(always)]
    fn default() -> AesCtl {
        <crate::RegValueT<AesCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod aes_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct KeySize_SPEC;
    pub type KeySize = crate::EnumBitfieldStruct<u8, KeySize_SPEC>;
    impl KeySize {
        #[doc = "N/A"]
        pub const AES_128: Self = Self::new(0);

        #[doc = "N/A"]
        pub const AES_192: Self = Self::new(1);

        #[doc = "N/A"]
        pub const AES_256: Self = Self::new(2);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result_SPEC;
impl crate::sealed::RegSpec for Result_SPEC {
    type DataType = u32;
}

#[doc = "Result"]
pub type Result = crate::RegValueT<Result_SPEC>;

impl Result {
    #[doc = "BLOCK_CMP operation (DATA\\[0\\]):\n\'0\': source 0 equals source 1.\n\'1\': source 0 does NOT equal source 1.\n\nCRC operation (DATA\\[31:0\\]). State of a 32-bit Linear Feedback Shift Registers (LFSR) that is used to implement CRC. This register needs to be initialized by SW to provide the CRC seed value.\n\nThe seed value should be aligned such that the more significant bits (bit 31 and down) contain the seed value and the less significant bits (bit 0 and up) contain padding \'0\'s.  \n\nNote that SW can write this field. This functionality can be used prevent information leakage."]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Result_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Result_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Result {
    #[inline(always)]
    fn default() -> Result {
        <crate::RegValueT<Result_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrcCtl_SPEC;
impl crate::sealed::RegSpec for CrcCtl_SPEC {
    type DataType = u32;
}

#[doc = "CRC control"]
pub type CrcCtl = crate::RegValueT<CrcCtl_SPEC>;

impl CrcCtl {
    #[doc = "Specifies the bit order in which a data Byte is processed (reversal is performed after XORing):\n\'0\': Most significant bit (bit 1) first.\n\'1\': Least significant bit (bit 0) first."]
    #[inline(always)]
    pub fn data_reverse(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, CrcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, CrcCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies whether the remainder is bit reversed (reversal is performed after XORing):\n\'0\': No.\n\'1\': Yes."]
    #[inline(always)]
    pub fn rem_reverse(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, CrcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, CrcCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for CrcCtl {
    #[inline(always)]
    fn default() -> CrcCtl {
        <crate::RegValueT<CrcCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrcDataCtl_SPEC;
impl crate::sealed::RegSpec for CrcDataCtl_SPEC {
    type DataType = u32;
}

#[doc = "CRC data control"]
pub type CrcDataCtl = crate::RegValueT<CrcDataCtl_SPEC>;

impl CrcDataCtl {
    #[doc = "Specifies a byte mask with which each data byte is XOR\'d. The XOR is performed before data reversal."]
    #[inline(always)]
    pub fn data_xor(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CrcDataCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,CrcDataCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CrcDataCtl {
    #[inline(always)]
    fn default() -> CrcDataCtl {
        <crate::RegValueT<CrcDataCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrcPolCtl_SPEC;
impl crate::sealed::RegSpec for CrcPolCtl_SPEC {
    type DataType = u32;
}

#[doc = "CRC polynomial control"]
pub type CrcPolCtl = crate::RegValueT<CrcPolCtl_SPEC>;

impl CrcPolCtl {
    #[doc = "CRC polynomial. The polynomial is represented WITHOUT the high order bit (this bit is always assumed \'1\'). The polynomial should be aligned/shifted such that the more significant bits (bit 31 and down) contain the polynomial and the less significant bits (bit 0 and up) contain padding \'0\'s. Some frequently used polynomials:\n- CRC32: POLYNOMIAL is 0x04c11db7 (x^32 + x^26 + x^23 + x^22 + x^16 + x^12 + x^11 + x^10 + x^8 + x^7 + x^5 + x^4 + x^2 + x + 1).\n- CRC16: POLYNOMIAL is 0x80050000 (x^16 + x^15 + x^2 + 1, shifted by 16 bit positions).\n- CRC16 CCITT: POLYNOMIAL is 0x10210000 (x^16 + x^12 + x^5 + 1, shifted by 16 bit positions)."]
    #[inline(always)]
    pub fn polynomial(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        CrcPolCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CrcPolCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CrcPolCtl {
    #[inline(always)]
    fn default() -> CrcPolCtl {
        <crate::RegValueT<CrcPolCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrcRemCtl_SPEC;
impl crate::sealed::RegSpec for CrcRemCtl_SPEC {
    type DataType = u32;
}

#[doc = "CRC remainder control"]
pub type CrcRemCtl = crate::RegValueT<CrcRemCtl_SPEC>;

impl CrcRemCtl {
    #[doc = "Specifies a mask with which the CRC_LFSR_CTL.LFSR32 register is XOR\'d to produce a remainder. The XOR is performed before remainder reversal."]
    #[inline(always)]
    pub fn rem_xor(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        CrcRemCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CrcRemCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CrcRemCtl {
    #[inline(always)]
    fn default() -> CrcRemCtl {
        <crate::RegValueT<CrcRemCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrcRemResult_SPEC;
impl crate::sealed::RegSpec for CrcRemResult_SPEC {
    type DataType = u32;
}

#[doc = "CRC remainder result"]
pub type CrcRemResult = crate::RegValueT<CrcRemResult_SPEC>;

impl CrcRemResult {
    #[doc = "Remainder value. The alignment of the remainder depends on CRC_REM_CTL0.REM_REVERSE: \n\'0\': the more significant bits (bit 31 and down) contain the remainder.\n\'1\': the less significant bits (bit 0 and up) contain the remainder. \n\nNote: This field is combinatorially derived from CRC_LFSR_CTL.LFSR32, CRC_REM_CTL0.REM_REVERSE and CRC_REM_CTL1.REM_XOR."]
    #[inline(always)]
    pub fn rem(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        CrcRemResult_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CrcRemResult_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CrcRemResult {
    #[inline(always)]
    fn default() -> CrcRemResult {
        <crate::RegValueT<CrcRemResult_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VuCtl0_SPEC;
impl crate::sealed::RegSpec for VuCtl0_SPEC {
    type DataType = u32;
}

#[doc = "Vector unit control 0"]
pub type VuCtl0 = crate::RegValueT<VuCtl0_SPEC>;

impl VuCtl0 {
    #[doc = "Specifies if a conditional instruction is executed or not, when its condition code evaluates to false/\'0\'.\n\'0\': The instruction is NOT executed. As a result, the instruction may be handled faster than when it is executed.\n\'1\': The instruction is executed, but the execution result (including status field information) is not reflected in the IP. The instruction is handled just as fast as when it is executed.\n\nNote: a conditional instruction with a condition code that evaluates to false/\'0\' does not affect the architectural state: VU_STATUS fields, memory or register-file data.\n\nNote: Always execution is useful to prevent/complicate differential timing and differential power attacks."]
    #[inline(always)]
    pub fn always_execute(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, VuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, VuCtl0_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for VuCtl0 {
    #[inline(always)]
    fn default() -> VuCtl0 {
        <crate::RegValueT<VuCtl0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VuCtl1_SPEC;
impl crate::sealed::RegSpec for VuCtl1_SPEC {
    type DataType = u32;
}

#[doc = "Vector unit control 1"]
pub type VuCtl1 = crate::RegValueT<VuCtl1_SPEC>;

impl VuCtl1 {
    #[doc = "Specifies the memory address for the vector unit operand memory region. The register-file registers provide 13-bit word offsets within this memory region. Given ADDR\\[31:8\\], VU_VTL2.MASK\\[14:8\\] and a 13-bit word offset offset\\[14:2\\], a vector operand memory address VU_OPERAND_ADDR\\[31:0\\] is calculated as follows:\n- VU_OPERAND_ADDR\\[31:15\\] = ADDR\\[31:15\\]\n- VU_OPERAND_ADDR\\[14:8\\] = (ADDR\\[14:8\\] & MASK\\[14:8\\]) | (offset\\[14:8\\] & ~MASK\\[14:8\\])\n- VU_OPERAND_ADDR\\[7:2\\] = offset\\[7:2\\]\n- VU_OPERAND_ADDR\\[1:0\\] = 0 (always word aligned)\n\nThe vector unit operand memory region uses either the IP\'s memory buffer or system memory. For best performance, the IP\'s memory buffer should be used and ADDR should be set to MEM_BUFF and MASK should specify the IP memory buffer size. \n\nIf a vector operand memory address is mapped on a memory hole, read accesses return a \'0\' and write accesses are ignored\n\nNote: The base address of the IP internal memory buffer is equal to IP_ADDR + MEM_BUFF where.\n- IP_ADDR is the top-level design time parameter.\n- MEM_BUFF is address offset value for MEM_BUFF MMIO register.."]
    #[inline(always)]
    pub fn addr24(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, VuCtl1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,VuCtl1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for VuCtl1 {
    #[inline(always)]
    fn default() -> VuCtl1 {
        <crate::RegValueT<VuCtl1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VuCtl2_SPEC;
impl crate::sealed::RegSpec for VuCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Vector unit control 2"]
pub type VuCtl2 = crate::RegValueT<VuCtl2_SPEC>;

impl VuCtl2 {
    #[doc = "Specifies the size of  the vector operand memory region. Legal values:\n\'0b0000000\': 32 KB memory region (VU_VTL1.ADDR\\[14:8\\] ignored).\n\'0b1000000\': 16 KB memory region (VU_VTL1.ADDR\\[13:8\\] ignored).\n\'0b1100000\': 8 KB memory region (VU_VTL1.ADDR\\[12:8\\] ignored).\n\'0b1110000\': 4 KB memory region (VU_VTL1.ADDR\\[11:8\\] ignored).\n\'0b1111000\': 2 KB memory region (VU_VTL1.ADDR\\[10:8\\] ignored).\n\'0b1111100\': 1 KB memory region (VU_VTL1.ADDR\\[9:8\\] ignored).\n\'0b1111110\': 512 B memory region (VU_VTL1.ADDR\\[8\\] ignored).\n\'0b1111111\': 256 B memory region.\n\nNote: the default specifies a 256 B memory region."]
    #[inline(always)]
    pub fn mask(
        self,
    ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, VuCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x7f,1,0,u8,u8,VuCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for VuCtl2 {
    #[inline(always)]
    fn default() -> VuCtl2 {
        <crate::RegValueT<VuCtl2_SPEC> as RegisterValue<_>>::new(32512)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VuStatus_SPEC;
impl crate::sealed::RegSpec for VuStatus_SPEC {
    type DataType = u32;
}

#[doc = "Vector unit status"]
pub type VuStatus = crate::RegValueT<VuStatus_SPEC>;

impl VuStatus {
    #[doc = "STATUS CARRY field."]
    #[inline(always)]
    pub fn carry(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, VuStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, VuStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "STATUS EVEN field."]
    #[inline(always)]
    pub fn even(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, VuStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, VuStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "STATUS ZERO field."]
    #[inline(always)]
    pub fn zero(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, VuStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, VuStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "STATUS ONE field."]
    #[inline(always)]
    pub fn one(self) -> crate::common::RegisterFieldBool<3, 1, 0, VuStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, VuStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for VuStatus {
    #[inline(always)]
    fn default() -> VuStatus {
        <crate::RegValueT<VuStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VuRfData_SPEC;
impl crate::sealed::RegSpec for VuRfData_SPEC {
    type DataType = u32;
}

#[doc = "Vector unit register-file"]
pub type VuRfData = crate::RegValueT<VuRfData_SPEC>;

impl VuRfData {
    #[doc = "Vector unit register-file data. A register-file register has the following layout:\nDATA\\[28:16\\]: data (typically used as a word offset in vector unit operand memory).\nDATA\\[12:0\\]: bit size minus 1."]
    #[inline(always)]
    pub fn data32(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, VuRfData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,VuRfData_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for VuRfData {
    #[inline(always)]
    fn default() -> VuRfData {
        <crate::RegValueT<VuRfData_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyAddr0Ctl_SPEC;
impl crate::sealed::RegSpec for DevKeyAddr0Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Device key address 0 control"]
pub type DevKeyAddr0Ctl = crate::RegValueT<DevKeyAddr0Ctl_SPEC>;

impl DevKeyAddr0Ctl {
    #[doc = "Specifies if the address in the associated DEV_KEY_ADDR0 is valid:\n\'0\': Address not valid; i.e. no device key specified.\n\'1\': Address valid; i.e. device key specified.\n\nNote: A LOAD_DEV_KEY instruction requires that the device key\'s valid field is \'1\'."]
    #[inline(always)]
    pub fn valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, DevKeyAddr0Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,DevKeyAddr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DevKeyAddr0Ctl {
    #[inline(always)]
    fn default() -> DevKeyAddr0Ctl {
        <crate::RegValueT<DevKeyAddr0Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyAddr0_SPEC;
impl crate::sealed::RegSpec for DevKeyAddr0_SPEC {
    type DataType = u32;
}

#[doc = "Device key address 0"]
pub type DevKeyAddr0 = crate::RegValueT<DevKeyAddr0_SPEC>;

impl DevKeyAddr0 {
    #[doc = "Specifies the memory address of the device key in memory. A LOAD_DEV_KEY instruction uses this address to load a device key from memory into the IP register buffer blocks 4 and 5."]
    #[inline(always)]
    pub fn addr32(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DevKeyAddr0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevKeyAddr0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DevKeyAddr0 {
    #[inline(always)]
    fn default() -> DevKeyAddr0 {
        <crate::RegValueT<DevKeyAddr0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyAddr1Ctl_SPEC;
impl crate::sealed::RegSpec for DevKeyAddr1Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Device key address 1 control"]
pub type DevKeyAddr1Ctl = crate::RegValueT<DevKeyAddr1Ctl_SPEC>;

impl DevKeyAddr1Ctl {
    #[doc = "See DEV_KEY_ADDR0_CTL."]
    #[inline(always)]
    pub fn valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, DevKeyAddr1Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,DevKeyAddr1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DevKeyAddr1Ctl {
    #[inline(always)]
    fn default() -> DevKeyAddr1Ctl {
        <crate::RegValueT<DevKeyAddr1Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyAddr1_SPEC;
impl crate::sealed::RegSpec for DevKeyAddr1_SPEC {
    type DataType = u32;
}

#[doc = "Device key address 1 control"]
pub type DevKeyAddr1 = crate::RegValueT<DevKeyAddr1_SPEC>;

impl DevKeyAddr1 {
    #[doc = "See DEV_KEY_ADDR0."]
    #[inline(always)]
    pub fn addr32(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DevKeyAddr1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevKeyAddr1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DevKeyAddr1 {
    #[inline(always)]
    fn default() -> DevKeyAddr1 {
        <crate::RegValueT<DevKeyAddr1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyStatus_SPEC;
impl crate::sealed::RegSpec for DevKeyStatus_SPEC {
    type DataType = u32;
}

#[doc = "Device key status"]
pub type DevKeyStatus = crate::RegValueT<DevKeyStatus_SPEC>;

impl DevKeyStatus {
    #[doc = "Specifies if a device key is present in the IP register buffer blocks 4 and 5.\n\nHW sets this field to \'1\' on successful completion of a LOAD_DEV_KEY instruction.\nHW clears this field to \'0\' when a CLEAR instruction is executed (the CLEAR instruction also sets the IP register buffer to \'0\')."]
    #[inline(always)]
    pub fn loaded(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DevKeyStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,DevKeyStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DevKeyStatus {
    #[inline(always)]
    fn default() -> DevKeyStatus {
        <crate::RegValueT<DevKeyStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyCtl0_SPEC;
impl crate::sealed::RegSpec for DevKeyCtl0_SPEC {
    type DataType = u32;
}

#[doc = "Device key control 0"]
pub type DevKeyCtl0 = crate::RegValueT<DevKeyCtl0_SPEC>;

impl DevKeyCtl0 {
    #[doc = "Specifies if a LOAD_DEV_KEY instruction is allowed to use the device key in memory:\n\'0\': Not allowed.\n\'1\': Allowed.\n\nNote: For successful completion of a LOAD_DEV_KEY instruction, both the associated DEV_KEY_ADDR_CTL.VALID and DEV_KEY_CTL.ALLOWED fields must be \'1\'. On successful instruction completion, DEV_KEY_STATUS.LOADED is set to \'1\'. On unsuccessful completion, the instruction FIFO is cleared and the IP is locked; an Active reset or an IP reset (CTL.ENABLED), which reinitializes the IP, is required.\n\nNote: A LOAD_DEV_KEY loads the device key from memory with protection context \'0\'."]
    #[inline(always)]
    pub fn allowed(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DevKeyCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,DevKeyCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DevKeyCtl0 {
    #[inline(always)]
    fn default() -> DevKeyCtl0 {
        <crate::RegValueT<DevKeyCtl0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DevKeyCtl1_SPEC;
impl crate::sealed::RegSpec for DevKeyCtl1_SPEC {
    type DataType = u32;
}

#[doc = "Device key control 1"]
pub type DevKeyCtl1 = crate::RegValueT<DevKeyCtl1_SPEC>;

impl DevKeyCtl1 {
    #[doc = "See DEV_KEY_CTL0."]
    #[inline(always)]
    pub fn allowed(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DevKeyCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,DevKeyCtl1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DevKeyCtl1 {
    #[inline(always)]
    fn default() -> DevKeyCtl1 {
        <crate::RegValueT<DevKeyCtl1_SPEC> as RegisterValue<_>>::new(0)
    }
}
