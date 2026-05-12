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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Tue, 12 May 2026 17:21:48 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"SRSS Core Registers"]
unsafe impl ::core::marker::Send for super::Srss {}
unsafe impl ::core::marker::Sync for super::Srss {}
impl super::Srss {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "High Voltage / Low Voltage Detector (HVLVD) Status Register"]
    #[inline(always)]
    pub const fn pwr_lvd_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrLvdStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrLvdStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "High Voltage / Low Voltage Detector (HVLVD) Status Register #2"]
    #[inline(always)]
    pub const fn pwr_lvd_status2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrLvdStatus2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrLvdStatus2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Clock DSI Select Register"]
    #[inline(always)]
    pub const fn clk_dsi_select(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkDsiSelect_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x100usize))
        }
    }

    #[doc = "Fast Clock Output Select Register"]
    #[inline(always)]
    pub const fn clk_output_fast(
        &self,
    ) -> &'static crate::common::Reg<self::ClkOutputFast_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkOutputFast_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(320usize),
            )
        }
    }

    #[doc = "Slow Clock Output Select Register"]
    #[inline(always)]
    pub const fn clk_output_slow(
        &self,
    ) -> &'static crate::common::Reg<self::ClkOutputSlow_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkOutputSlow_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(324usize),
            )
        }
    }

    #[doc = "Clock Calibration Counter 1"]
    #[inline(always)]
    pub const fn clk_cal_cnt1(
        &self,
    ) -> &'static crate::common::Reg<self::ClkCalCnt1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkCalCnt1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(328usize),
            )
        }
    }

    #[doc = "Clock Calibration Counter 2"]
    #[inline(always)]
    pub const fn clk_cal_cnt2(
        &self,
    ) -> &'static crate::common::Reg<self::ClkCalCnt2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ClkCalCnt2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(332usize),
            )
        }
    }

    #[doc = "SRSS Interrupt Register"]
    #[inline(always)]
    pub const fn srss_intr(
        &self,
    ) -> &'static crate::common::Reg<self::SrssIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SrssIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "SRSS Interrupt Set Register"]
    #[inline(always)]
    pub const fn srss_intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::SrssIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SrssIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(516usize),
            )
        }
    }

    #[doc = "SRSS Interrupt Mask Register"]
    #[inline(always)]
    pub const fn srss_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::SrssIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SrssIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "SRSS Interrupt Masked Register"]
    #[inline(always)]
    pub const fn srss_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::SrssIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SrssIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(524usize),
            )
        }
    }

    #[doc = "SRSS Additional Interrupt Register"]
    #[inline(always)]
    pub const fn srss_aintr(
        &self,
    ) -> &'static crate::common::Reg<self::SrssAintr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SrssAintr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(768usize),
            )
        }
    }

    #[doc = "SRSS Additional Interrupt Set Register"]
    #[inline(always)]
    pub const fn srss_aintr_set(
        &self,
    ) -> &'static crate::common::Reg<self::SrssAintrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SrssAintrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(772usize),
            )
        }
    }

    #[doc = "SRSS Additional Interrupt Mask Register"]
    #[inline(always)]
    pub const fn srss_aintr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::SrssAintrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SrssAintrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(776usize),
            )
        }
    }

    #[doc = "SRSS Additional Interrupt Masked Register"]
    #[inline(always)]
    pub const fn srss_aintr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::SrssAintrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SrssAintrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(780usize),
            )
        }
    }

    #[doc = "Debug Control Register"]
    #[inline(always)]
    pub const fn boot_dlm_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::BootDlmCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BootDlmCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1028usize),
            )
        }
    }

    #[doc = "Debug Control Register 2"]
    #[inline(always)]
    pub const fn boot_dlm_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::BootDlmCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BootDlmCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1032usize),
            )
        }
    }

    #[doc = "Debug Status Register"]
    #[inline(always)]
    pub const fn boot_dlm_status(
        &self,
    ) -> &'static crate::common::Reg<self::BootDlmStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BootDlmStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1036usize),
            )
        }
    }

    #[doc = "Soft Reset Trigger Register"]
    #[inline(always)]
    pub const fn res_soft_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ResSoftCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ResSoftCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1040usize),
            )
        }
    }

    #[doc = "Boot Execution Status Register"]
    #[inline(always)]
    pub const fn boot_status(
        &self,
    ) -> &'static crate::common::Reg<self::BootStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BootStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1048usize),
            )
        }
    }

    #[doc = "Warm Boot Entry Address"]
    #[inline(always)]
    pub const fn boot_entry(
        &self,
    ) -> &'static crate::common::Reg<self::BootEntry_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BootEntry_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1072usize),
            )
        }
    }

    #[doc = "HIBERNATE Data Register"]
    #[inline(always)]
    pub const fn pwr_hib_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::PwrHibData_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }

    #[doc = "Hibernate Wakeup Mask Register"]
    #[inline(always)]
    pub const fn pwr_hib_wake_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrHibWakeCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrHibWakeCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2208usize),
            )
        }
    }

    #[doc = "Hibernate Wakeup Polarity Register"]
    #[inline(always)]
    pub const fn pwr_hib_wake_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrHibWakeCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrHibWakeCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2212usize),
            )
        }
    }

    #[doc = "Hibernate Wakeup Cause Register"]
    #[inline(always)]
    pub const fn pwr_hib_wake_cause(
        &self,
    ) -> &'static crate::common::Reg<self::PwrHibWakeCause_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrHibWakeCause_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2220usize),
            )
        }
    }

    #[doc = "Power Mode Control"]
    #[inline(always)]
    pub const fn pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCtl_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrCtl_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }

    #[doc = "Power Mode Control 2"]
    #[inline(always)]
    pub const fn pwr_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "HIBERNATE Mode Register"]
    #[inline(always)]
    pub const fn pwr_hibernate(
        &self,
    ) -> &'static crate::common::Reg<self::PwrHibernate_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrHibernate_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4104usize),
            )
        }
    }

    #[doc = "Buck Control Register"]
    #[inline(always)]
    pub const fn pwr_buck_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrBuckCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrBuckCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4112usize),
            )
        }
    }

    #[doc = "Buck Control Register 2"]
    #[inline(always)]
    pub const fn pwr_buck_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrBuckCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrBuckCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4116usize),
            )
        }
    }

    #[doc = "Supply Supervision Control Register"]
    #[inline(always)]
    pub const fn pwr_ssv_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrSsvCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrSsvCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4120usize),
            )
        }
    }

    #[doc = "Supply Supervision Status Register"]
    #[inline(always)]
    pub const fn pwr_ssv_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrSsvStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrSsvStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4124usize),
            )
        }
    }

    #[doc = "High Voltage / Low Voltage Detector (HVLVD) Configuration Register"]
    #[inline(always)]
    pub const fn pwr_lvd_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrLvdCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrLvdCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4128usize),
            )
        }
    }

    #[doc = "High Voltage / Low Voltage Detector (HVLVD) Configuration Register #2"]
    #[inline(always)]
    pub const fn pwr_lvd_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrLvdCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrLvdCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4132usize),
            )
        }
    }

    #[doc = "REGHC Control Register"]
    #[inline(always)]
    pub const fn pwr_reghc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrReghcCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrReghcCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4136usize),
            )
        }
    }

    #[doc = "REGHC Status Register"]
    #[inline(always)]
    pub const fn pwr_reghc_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrReghcStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrReghcStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4140usize),
            )
        }
    }

    #[doc = "REGHC Control Register 2"]
    #[inline(always)]
    pub const fn pwr_reghc_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrReghcCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrReghcCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4144usize),
            )
        }
    }

    #[doc = "PMIC Control Register"]
    #[inline(always)]
    pub const fn pwr_pmic_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrPmicCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrPmicCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4288usize),
            )
        }
    }

    #[doc = "PMIC Status Register"]
    #[inline(always)]
    pub const fn pwr_pmic_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrPmicStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrPmicStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4292usize),
            )
        }
    }

    #[doc = "PMIC Control Register 2"]
    #[inline(always)]
    pub const fn pwr_pmic_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrPmicCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrPmicCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4296usize),
            )
        }
    }

    #[doc = "PMIC Control Register 4"]
    #[inline(always)]
    pub const fn pwr_pmic_ctl4(
        &self,
    ) -> &'static crate::common::Reg<self::PwrPmicCtl4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrPmicCtl4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4304usize),
            )
        }
    }

    #[doc = "Clock Path Select Register"]
    #[inline(always)]
    pub const fn clk_path_select(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkPathSelect_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1200usize))
        }
    }

    #[doc = "Clock Root Select Register"]
    #[inline(always)]
    pub const fn clk_root_select(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkRootSelect_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1240usize))
        }
    }

    #[doc = "Clock Root Direct Select Register"]
    #[inline(always)]
    pub const fn clk_direct_select(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkDirectSelect_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1280usize))
        }
    }

    #[doc = "Clock selection register"]
    #[inline(always)]
    pub const fn clk_select(
        &self,
    ) -> &'static crate::common::Reg<self::ClkSelect_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkSelect_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5376usize),
            )
        }
    }

    #[doc = "ILO0 Configuration"]
    #[inline(always)]
    pub const fn clk_ilo0_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkIlo0Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkIlo0Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5384usize),
            )
        }
    }

    #[doc = "ILO1 Configuration"]
    #[inline(always)]
    pub const fn clk_ilo1_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkIlo1Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkIlo1Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5388usize),
            )
        }
    }

    #[doc = "IMO Configuration"]
    #[inline(always)]
    pub const fn clk_imo_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkImoConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkImoConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5400usize),
            )
        }
    }

    #[doc = "ECO Configuration Register"]
    #[inline(always)]
    pub const fn clk_eco_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkEcoConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkEcoConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5404usize),
            )
        }
    }

    #[doc = "ECO Prescaler Configuration Register"]
    #[inline(always)]
    pub const fn clk_eco_prescale(
        &self,
    ) -> &'static crate::common::Reg<self::ClkEcoPrescale_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkEcoPrescale_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5408usize),
            )
        }
    }

    #[doc = "ECO Status Register"]
    #[inline(always)]
    pub const fn clk_eco_status(
        &self,
    ) -> &'static crate::common::Reg<self::ClkEcoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ClkEcoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5412usize),
            )
        }
    }

    #[doc = "Precision ILO Configuration Register"]
    #[inline(always)]
    pub const fn clk_pilo_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkPiloConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkPiloConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5416usize),
            )
        }
    }

    #[doc = "FLL Configuration Register"]
    #[inline(always)]
    pub const fn clk_fll_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkFllConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkFllConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5424usize),
            )
        }
    }

    #[doc = "FLL Configuration Register 2"]
    #[inline(always)]
    pub const fn clk_fll_config2(
        &self,
    ) -> &'static crate::common::Reg<self::ClkFllConfig2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkFllConfig2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5428usize),
            )
        }
    }

    #[doc = "FLL Configuration Register 3"]
    #[inline(always)]
    pub const fn clk_fll_config3(
        &self,
    ) -> &'static crate::common::Reg<self::ClkFllConfig3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkFllConfig3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5432usize),
            )
        }
    }

    #[doc = "FLL Configuration Register 4"]
    #[inline(always)]
    pub const fn clk_fll_config4(
        &self,
    ) -> &'static crate::common::Reg<self::ClkFllConfig4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkFllConfig4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5436usize),
            )
        }
    }

    #[doc = "FLL Status Register"]
    #[inline(always)]
    pub const fn clk_fll_status(
        &self,
    ) -> &'static crate::common::Reg<self::ClkFllStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkFllStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5440usize),
            )
        }
    }

    #[doc = "ECO Configuration Register 2"]
    #[inline(always)]
    pub const fn clk_eco_config2(
        &self,
    ) -> &'static crate::common::Reg<self::ClkEcoConfig2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkEcoConfig2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5444usize),
            )
        }
    }

    #[doc = "ILO Configuration"]
    #[inline(always)]
    pub const fn clk_ilo_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkIloConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkIloConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5448usize),
            )
        }
    }

    #[doc = "ILO Trim Register"]
    #[inline(always)]
    pub const fn clk_trim_ilo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ClkTrimIloCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkTrimIloCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5452usize),
            )
        }
    }

    #[doc = "ILO0 Trim Register"]
    #[inline(always)]
    pub const fn clk_trim_ilo0_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ClkTrimIlo0Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkTrimIlo0Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5456usize),
            )
        }
    }

    #[doc = "Medium Frequency Clock Select Register"]
    #[inline(always)]
    pub const fn clk_mf_select(
        &self,
    ) -> &'static crate::common::Reg<self::ClkMfSelect_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkMfSelect_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5460usize),
            )
        }
    }

    #[doc = "MFO Configuration Register"]
    #[inline(always)]
    pub const fn clk_mfo_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkMfoConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkMfoConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5464usize),
            )
        }
    }

    #[doc = "IHO Configuration Register"]
    #[inline(always)]
    pub const fn clk_iho_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkIhoConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkIhoConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5472usize),
            )
        }
    }

    #[doc = "Alternate High Frequency Clock Control Register"]
    #[inline(always)]
    pub const fn clk_althf_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ClkAlthfCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkAlthfCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5476usize),
            )
        }
    }

    #[doc = "PLL Configuration Register"]
    #[inline(always)]
    pub const fn clk_pll_config(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkPllConfig_SPEC, crate::common::RW>,
        15,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1600usize))
        }
    }

    #[doc = "PLL Status Register"]
    #[inline(always)]
    pub const fn clk_pll_status(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkPllStatus_SPEC, crate::common::RW>,
        15,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1640usize))
        }
    }

    #[doc = "Select CSV Reference clock for Active domain"]
    #[inline(always)]
    pub const fn csv_ref_sel(
        &self,
    ) -> &'static crate::common::Reg<self::CsvRefSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CsvRefSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5888usize),
            )
        }
    }

    #[doc = "Reset Cause Observation Register"]
    #[inline(always)]
    pub const fn res_cause(
        &self,
    ) -> &'static crate::common::Reg<self::ResCause_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ResCause_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6144usize),
            )
        }
    }

    #[doc = "Reset Cause Observation Register 2"]
    #[inline(always)]
    pub const fn res_cause2(
        &self,
    ) -> &'static crate::common::Reg<self::ResCause2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ResCause2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6148usize),
            )
        }
    }

    #[doc = "Extended Reset Cause Observation Register"]
    #[inline(always)]
    pub const fn res_cause_extend(
        &self,
    ) -> &'static crate::common::Reg<self::ResCauseExtend_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ResCauseExtend_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6152usize),
            )
        }
    }

    #[doc = "Programmable XRES Control Register"]
    #[inline(always)]
    pub const fn res_pxres_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ResPxresCtl_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::ResPxresCtl_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(6164usize),
            )
        }
    }

    #[doc = "Core Buck Control Register"]
    #[inline(always)]
    pub const fn pwr_cbuck_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCbuckCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrCbuckCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7168usize),
            )
        }
    }

    #[doc = "Core Buck Control Register 2"]
    #[inline(always)]
    pub const fn pwr_cbuck_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCbuckCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrCbuckCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7172usize),
            )
        }
    }

    #[doc = "Core Buck Control Register 3"]
    #[inline(always)]
    pub const fn pwr_cbuck_ctl3(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCbuckCtl3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrCbuckCtl3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7176usize),
            )
        }
    }

    #[doc = "Core Buck Status Register"]
    #[inline(always)]
    pub const fn pwr_cbuck_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCbuckStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrCbuckStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(7180usize),
            )
        }
    }

    #[doc = "Step Down Regulator 0 Control Register"]
    #[inline(always)]
    pub const fn pwr_sdr0_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrSdr0Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrSdr0Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7184usize),
            )
        }
    }

    #[doc = "Step Down Regulator 1 Control Register"]
    #[inline(always)]
    pub const fn pwr_sdr1_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrSdr1Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrSdr1Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7188usize),
            )
        }
    }

    #[doc = "HVLDO0 Control Register"]
    #[inline(always)]
    pub const fn pwr_hvldo0_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrHvldo0Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrHvldo0Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7216usize),
            )
        }
    }

    #[doc = "SECURE TEST and FIRMWARE TEST Key control register"]
    #[inline(always)]
    pub const fn tst_xres_secure(
        &self,
    ) -> &'static crate::common::Reg<self::TstXresSecure_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TstXresSecure_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8276usize),
            )
        }
    }

    #[doc = "CBUCK Trim Register"]
    #[inline(always)]
    pub const fn pwr_trim_cbuck_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrTrimCbuckCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrTrimCbuckCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8364usize),
            )
        }
    }

    #[doc = "Power System Trim Register"]
    #[inline(always)]
    pub const fn pwr_trim_pwrsys_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrTrimPwrsysCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrTrimPwrsysCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8416usize),
            )
        }
    }

    #[doc = "Power System Trim Register 2"]
    #[inline(always)]
    pub const fn pwr_trim_pwrsys_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::PwrTrimPwrsysCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrTrimPwrsysCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8420usize),
            )
        }
    }

    #[doc = "ECO Trim Register"]
    #[inline(always)]
    pub const fn clk_trim_eco_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ClkTrimEcoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkTrimEcoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12316usize),
            )
        }
    }

    #[doc = "ILO1 Trim Register"]
    #[inline(always)]
    pub const fn clk_trim_ilo1_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ClkTrimIlo1Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkTrimIlo1Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12832usize),
            )
        }
    }

    #[doc = "Watchdog Counter Control Register (Type A)"]
    #[inline(always)]
    pub const fn wdt_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::WdtCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::WdtCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(49152usize),
            )
        }
    }

    #[doc = "Watchdog Counter Count Register (Type A)"]
    #[inline(always)]
    pub const fn wdt_cnt(
        &self,
    ) -> &'static crate::common::Reg<self::WdtCnt_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::WdtCnt_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(49156usize),
            )
        }
    }

    #[doc = "Watchdog Counter Match Register (Type A)"]
    #[inline(always)]
    pub const fn wdt_match(
        &self,
    ) -> &'static crate::common::Reg<self::WdtMatch_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::WdtMatch_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(49160usize),
            )
        }
    }

    #[doc = "Watchdog Counter Match Register 2 (Type A)"]
    #[inline(always)]
    pub const fn wdt_match2(
        &self,
    ) -> &'static crate::common::Reg<self::WdtMatch2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::WdtMatch2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(49164usize),
            )
        }
    }

    #[doc = "Clock Supervisor (CSV) registers for Root clocks"]
    #[inline(always)]
    pub const fn csv_hf(self) -> crate::srss::CsvHf {
        unsafe { crate::srss::_CsvHf::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5120usize)) }
    }

    #[doc = "CSV registers for the CSV Reference clock"]
    #[inline(always)]
    pub const fn csv_ref(self) -> crate::srss::CsvRef {
        unsafe { crate::srss::_CsvRef::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5904usize)) }
    }

    #[doc = "CSV registers for LF clock"]
    #[inline(always)]
    pub const fn csv_lf(self) -> crate::srss::CsvLf {
        unsafe { crate::srss::_CsvLf::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5920usize)) }
    }

    #[doc = "CSV registers for ILO clock"]
    #[inline(always)]
    pub const fn csv_ilo(self) -> crate::srss::CsvIlo {
        unsafe { crate::srss::_CsvIlo::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5936usize)) }
    }

    #[doc = "DPLL LP Configuration Register"]
    #[inline(always)]
    pub fn clk_dpll_lp(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::_ClkDpllLp, 2, 0x20> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1a00usize))
        }
    }

    #[doc = "SRAM Trim registers"]
    #[inline(always)]
    pub const fn ram_trim(self) -> crate::srss::RamTrim {
        unsafe { crate::srss::_RamTrim::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(16384usize)) }
    }

    #[doc = "DPLL LP Trims"]
    #[inline(always)]
    pub fn clk_trim_dpll_lp(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::_ClkTrimDpllLp, 2, 0x20> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x4200usize))
        }
    }

    #[doc = "Multi-Counter Watchdog Timer (Type A)"]
    #[inline(always)]
    pub const fn mcwdt_struct(self) -> crate::srss::McwdtStruct {
        unsafe {
            crate::srss::_McwdtStruct::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(53248usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrLvdStatus_SPEC;
impl crate::sealed::RegSpec for PwrLvdStatus_SPEC {
    type DataType = u32;
}

#[doc = "High Voltage / Low Voltage Detector (HVLVD) Status Register"]
pub type PwrLvdStatus = crate::RegValueT<PwrLvdStatus_SPEC>;

impl PwrLvdStatus {
    #[doc = "HVLVD1 output.\n0: below voltage threshold\n1: above voltage threshold"]
    #[inline(always)]
    pub fn hvlvd1_ok(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrLvdStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,PwrLvdStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrLvdStatus {
    #[inline(always)]
    fn default() -> PwrLvdStatus {
        <crate::RegValueT<PwrLvdStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrLvdStatus2_SPEC;
impl crate::sealed::RegSpec for PwrLvdStatus2_SPEC {
    type DataType = u32;
}

#[doc = "High Voltage / Low Voltage Detector (HVLVD) Status Register #2"]
pub type PwrLvdStatus2 = crate::RegValueT<PwrLvdStatus2_SPEC>;

impl PwrLvdStatus2 {
    #[doc = "HVLVD2 output.\n0: below voltage threshold\n1: above voltage threshold"]
    #[inline(always)]
    pub fn hvlvd2_out(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrLvdStatus2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,PwrLvdStatus2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrLvdStatus2 {
    #[inline(always)]
    fn default() -> PwrLvdStatus2 {
        <crate::RegValueT<PwrLvdStatus2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkDsiSelect_SPEC;
impl crate::sealed::RegSpec for ClkDsiSelect_SPEC {
    type DataType = u32;
}

#[doc = "Clock DSI Select Register"]
pub type ClkDsiSelect = crate::RegValueT<ClkDsiSelect_SPEC>;

impl ClkDsiSelect {
    #[doc = "Selects a DSI source or low frequency clock for use in a clock path.  The output of this mux can be selected for clock PATH<i> using CLK_SELECT_PATH register.  Using the output of this mux as HFCLK source will result in undefined behavior.  It can be used to clocks to DSI or as reference inputs for the FLL/PLL, subject to the frequency limits of those circuits.  This mux is not glitch free, so do not change the selection while it is an actively selected clock."]
    #[inline(always)]
    pub fn dsi_mux(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1f,
        1,
        0,
        clk_dsi_select::DsiMux,
        clk_dsi_select::DsiMux,
        ClkDsiSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1f,
            1,
            0,
            clk_dsi_select::DsiMux,
            clk_dsi_select::DsiMux,
            ClkDsiSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClkDsiSelect {
    #[inline(always)]
    fn default() -> ClkDsiSelect {
        <crate::RegValueT<ClkDsiSelect_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_dsi_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct DsiMux_SPEC;
    pub type DsiMux = crate::EnumBitfieldStruct<u8, DsiMux_SPEC>;
    impl DsiMux {
        #[doc = "DSI0 - dsi_out\\[0\\]"]
        pub const DSI_OUT_0: Self = Self::new(0);

        #[doc = "DSI1 - dsi_out\\[1\\]"]
        pub const DSI_OUT_1: Self = Self::new(1);

        #[doc = "DSI2 - dsi_out\\[2\\]"]
        pub const DSI_OUT_2: Self = Self::new(2);

        #[doc = "DSI3 - dsi_out\\[3\\]"]
        pub const DSI_OUT_3: Self = Self::new(3);

        #[doc = "DSI4 - dsi_out\\[4\\]"]
        pub const DSI_OUT_4: Self = Self::new(4);

        #[doc = "DSI5 - dsi_out\\[5\\]"]
        pub const DSI_OUT_5: Self = Self::new(5);

        #[doc = "DSI6 - dsi_out\\[6\\]"]
        pub const DSI_OUT_6: Self = Self::new(6);

        #[doc = "DSI7 - dsi_out\\[7\\]"]
        pub const DSI_OUT_7: Self = Self::new(7);

        #[doc = "DSI8 - dsi_out\\[8\\]"]
        pub const DSI_OUT_8: Self = Self::new(8);

        #[doc = "DSI9 - dsi_out\\[9\\]"]
        pub const DSI_OUT_9: Self = Self::new(9);

        #[doc = "DSI10 - dsi_out\\[10\\]"]
        pub const DSI_OUT_10: Self = Self::new(10);

        #[doc = "DSI11 - dsi_out\\[11\\]"]
        pub const DSI_OUT_11: Self = Self::new(11);

        #[doc = "DSI12 - dsi_out\\[12\\]"]
        pub const DSI_OUT_12: Self = Self::new(12);

        #[doc = "DSI13 - dsi_out\\[13\\]"]
        pub const DSI_OUT_13: Self = Self::new(13);

        #[doc = "DSI14 - dsi_out\\[14\\]"]
        pub const DSI_OUT_14: Self = Self::new(14);

        #[doc = "DSI15 - dsi_out\\[15\\]"]
        pub const DSI_OUT_15: Self = Self::new(15);

        #[doc = "ILO - Internal Low-speed Oscillator #0"]
        pub const ILO: Self = Self::new(16);

        #[doc = "WCO - Watch-Crystal Oscillator"]
        pub const WCO: Self = Self::new(17);

        #[doc = "ALTLF - Alternate Low-Frequency Clock"]
        pub const ALTLF: Self = Self::new(18);

        #[doc = "PILO - Precision Internal Low-speed Oscillator"]
        pub const PILO: Self = Self::new(19);

        #[doc = "ILO1 - Internal Low-speed Oscillator #1, if present."]
        pub const ILO_1: Self = Self::new(20);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkOutputFast_SPEC;
impl crate::sealed::RegSpec for ClkOutputFast_SPEC {
    type DataType = u32;
}

#[doc = "Fast Clock Output Select Register"]
pub type ClkOutputFast = crate::RegValueT<ClkOutputFast_SPEC>;

impl ClkOutputFast {
    #[doc = "Select signal for fast clock output #0"]
    #[inline(always)]
    pub fn fast_sel0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        clk_output_fast::FastSel0,
        clk_output_fast::FastSel0,
        ClkOutputFast_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            clk_output_fast::FastSel0,
            clk_output_fast::FastSel0,
            ClkOutputFast_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Selects a clock path to use in fast clock output #0 logic."]
    #[inline(always)]
    pub fn path_sel0(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, ClkOutputFast_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,ClkOutputFast_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects a HFCLK tree for use in fast clock output #0"]
    #[inline(always)]
    pub fn hfclk_sel0(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, ClkOutputFast_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,ClkOutputFast_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Select signal for fast clock output #1"]
    #[inline(always)]
    pub fn fast_sel1(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xf,
        1,
        0,
        clk_output_fast::FastSel1,
        clk_output_fast::FastSel1,
        ClkOutputFast_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xf,
            1,
            0,
            clk_output_fast::FastSel1,
            clk_output_fast::FastSel1,
            ClkOutputFast_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Selects a clock path to use in fast clock output #1 logic."]
    #[inline(always)]
    pub fn path_sel1(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, ClkOutputFast_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,ClkOutputFast_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects a HFCLK tree for use in fast clock output #1 logic"]
    #[inline(always)]
    pub fn hfclk_sel1(
        self,
    ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, ClkOutputFast_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0xf,1,0,u8,u8,ClkOutputFast_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkOutputFast {
    #[inline(always)]
    fn default() -> ClkOutputFast {
        <crate::RegValueT<ClkOutputFast_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_output_fast {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct FastSel0_SPEC;
    pub type FastSel0 = crate::EnumBitfieldStruct<u8, FastSel0_SPEC>;
    impl FastSel0 {
        #[doc = "Disabled - output is 0.  For power savings, clocks are blocked before entering any muxes, including PATH_SEL0 and HFCLK_SEL0."]
        pub const NC: Self = Self::new(0);

        #[doc = "External Crystal Oscillator (ECO)"]
        pub const ECO: Self = Self::new(1);

        #[doc = "External clock input (EXTCLK)"]
        pub const EXTCLK: Self = Self::new(2);

        #[doc = "Alternate High-Frequency (ALTHF) clock input to SRSS"]
        pub const ALTHF: Self = Self::new(3);

        #[doc = "Timer clock.  It is grouped with the fast clocks because it may be a gated version of a fast clock, and therefore may have a short high pulse."]
        pub const TIMERCLK: Self = Self::new(4);

        #[doc = "Selects the clock path chosen by PATH_SEL0 field"]
        pub const PATH_SEL_0: Self = Self::new(5);

        #[doc = "Selects the output of the HFCLK_SEL0 mux"]
        pub const HFCLK_SEL_0: Self = Self::new(6);

        #[doc = "Selects the output of CLK_OUTPUT_SLOW.SLOW_SEL0"]
        pub const SLOW_SEL_0: Self = Self::new(7);

        #[doc = "Internal High-speed Oscillator (IHO)."]
        pub const IHO: Self = Self::new(8);

        #[doc = "clk_pwr: used for PPU and related components"]
        pub const PWR: Self = Self::new(9);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct FastSel1_SPEC;
    pub type FastSel1 = crate::EnumBitfieldStruct<u8, FastSel1_SPEC>;
    impl FastSel1 {
        #[doc = "Disabled - output is 0.  For power savings, clocks are blocked before entering any muxes, including PATH_SEL1 and HFCLK_SEL1."]
        pub const NC: Self = Self::new(0);

        #[doc = "External Crystal Oscillator (ECO)"]
        pub const ECO: Self = Self::new(1);

        #[doc = "External clock input (EXTCLK)"]
        pub const EXTCLK: Self = Self::new(2);

        #[doc = "Alternate High-Frequency (ALTHF) clock input to SRSS"]
        pub const ALTHF: Self = Self::new(3);

        #[doc = "Timer clock.  It is grouped with the fast clocks because it may be a gated version of a fast clock, and therefore may have a short high pulse."]
        pub const TIMERCLK: Self = Self::new(4);

        #[doc = "Selects the clock path chosen by PATH_SEL1 field"]
        pub const PATH_SEL_1: Self = Self::new(5);

        #[doc = "Selects the output of the HFCLK_SEL1 mux"]
        pub const HFCLK_SEL_1: Self = Self::new(6);

        #[doc = "Selects the output of CLK_OUTPUT_SLOW.SLOW_SEL1"]
        pub const SLOW_SEL_1: Self = Self::new(7);

        #[doc = "Internal High-speed Oscillator (IHO)."]
        pub const IHO: Self = Self::new(8);

        #[doc = "clk_pwr: used for PPU and related components"]
        pub const PWR: Self = Self::new(9);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkOutputSlow_SPEC;
impl crate::sealed::RegSpec for ClkOutputSlow_SPEC {
    type DataType = u32;
}

#[doc = "Slow Clock Output Select Register"]
pub type ClkOutputSlow = crate::RegValueT<ClkOutputSlow_SPEC>;

impl ClkOutputSlow {
    #[doc = "Select signal for slow clock output #0"]
    #[inline(always)]
    pub fn slow_sel0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        clk_output_slow::SlowSel0,
        clk_output_slow::SlowSel0,
        ClkOutputSlow_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            clk_output_slow::SlowSel0,
            clk_output_slow::SlowSel0,
            ClkOutputSlow_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Select signal for slow clock output #1"]
    #[inline(always)]
    pub fn slow_sel1(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xf,
        1,
        0,
        clk_output_slow::SlowSel1,
        clk_output_slow::SlowSel1,
        ClkOutputSlow_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xf,
            1,
            0,
            clk_output_slow::SlowSel1,
            clk_output_slow::SlowSel1,
            ClkOutputSlow_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClkOutputSlow {
    #[inline(always)]
    fn default() -> ClkOutputSlow {
        <crate::RegValueT<ClkOutputSlow_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_output_slow {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct SlowSel0_SPEC;
    pub type SlowSel0 = crate::EnumBitfieldStruct<u8, SlowSel0_SPEC>;
    impl SlowSel0 {
        #[doc = "Disabled - output is 0.  For power savings, clocks are blocked before entering any muxes."]
        pub const NC: Self = Self::new(0);

        #[doc = "Internal Low Speed Oscillator (ILO)"]
        pub const ILO: Self = Self::new(1);

        #[doc = "Watch-Crystal Oscillator (WCO)"]
        pub const WCO: Self = Self::new(2);

        #[doc = "Root of the Backup domain clock tree (BAK)"]
        pub const BAK: Self = Self::new(3);

        #[doc = "Alternate low-frequency clock input to SRSS (ALTLF)"]
        pub const ALTLF: Self = Self::new(4);

        #[doc = "Root of the low-speed clock tree (LFCLK)"]
        pub const LFCLK: Self = Self::new(5);

        #[doc = "Internal Main Oscillator (IMO).  This is grouped with the slow clocks so it can be observed during DEEPSLEEP entry/exit."]
        pub const IMO: Self = Self::new(6);

        #[doc = "Sleep Controller clock (SLPCTRL).  This is grouped with the slow clocks so it can be observed during DEEPSLEEP entry/exit."]
        pub const SLPCTRL: Self = Self::new(7);

        #[doc = "Precision Internal Low Speed Oscillator (PILO)"]
        pub const PILO: Self = Self::new(8);

        #[doc = "Internal Low Speed Oscillator (ILO1), if present on the product."]
        pub const ILO_1: Self = Self::new(9);

        #[doc = "ECO Prescaler (ECO_PRESCALER)"]
        pub const ECO_PRESCALER: Self = Self::new(10);

        #[doc = "LPECO"]
        pub const LPECO: Self = Self::new(11);

        #[doc = "LPECO Prescaler (LPECO_PRESCALER)"]
        pub const LPECO_PRESCALER: Self = Self::new(12);

        #[doc = "Medium Frequency Oscillator (MFO)"]
        pub const MFO: Self = Self::new(13);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct SlowSel1_SPEC;
    pub type SlowSel1 = crate::EnumBitfieldStruct<u8, SlowSel1_SPEC>;
    impl SlowSel1 {
        #[doc = "Disabled - output is 0.  For power savings, clocks are blocked before entering any muxes."]
        pub const NC: Self = Self::new(0);

        #[doc = "Internal Low Speed Oscillator (ILO)"]
        pub const ILO: Self = Self::new(1);

        #[doc = "Watch-Crystal Oscillator (WCO)"]
        pub const WCO: Self = Self::new(2);

        #[doc = "Root of the Backup domain clock tree (BAK)"]
        pub const BAK: Self = Self::new(3);

        #[doc = "Alternate low-frequency clock input to SRSS (ALTLF)"]
        pub const ALTLF: Self = Self::new(4);

        #[doc = "Root of the low-speed clock tree (LFCLK)"]
        pub const LFCLK: Self = Self::new(5);

        #[doc = "Internal Main Oscillator (IMO).  This is grouped with the slow clocks so it can be observed during DEEPSLEEP entry/exit."]
        pub const IMO: Self = Self::new(6);

        #[doc = "Sleep Controller clock (SLPCTRL).  This is grouped with the slow clocks so it can be observed during DEEPSLEEP entry/exit."]
        pub const SLPCTRL: Self = Self::new(7);

        #[doc = "Precision Internal Low Speed Oscillator (PILO)"]
        pub const PILO: Self = Self::new(8);

        #[doc = "Internal Low Speed Oscillator (ILO1), if present on the product."]
        pub const ILO_1: Self = Self::new(9);

        #[doc = "ECO Prescaler (ECO_PRESCALER)"]
        pub const ECO_PRESCALER: Self = Self::new(10);

        #[doc = "LPECO"]
        pub const LPECO: Self = Self::new(11);

        #[doc = "LPECO Prescaler (LPECO_PRESCALER)"]
        pub const LPECO_PRESCALER: Self = Self::new(12);

        #[doc = "Medium Frequency Oscillator (MFO)"]
        pub const MFO: Self = Self::new(13);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkCalCnt1_SPEC;
impl crate::sealed::RegSpec for ClkCalCnt1_SPEC {
    type DataType = u32;
}

#[doc = "Clock Calibration Counter 1"]
pub type ClkCalCnt1 = crate::RegValueT<ClkCalCnt1_SPEC>;

impl ClkCalCnt1 {
    #[doc = "Down-counter clocked on fast clock output #0 (see CLK_OUTPUT_FAST). This register always reads as zero.  Counting starts internally when this register is written with a nonzero value.  CAL_COUNTER_DONE goes immediately low to indicate that the counter has started and will be asserted when the counters are done.  Do not write this field unless CAL_COUNTER_DONE==1.  Both clocks must be running or the measurement will not complete, and this case can be recovered using CAL_RESET."]
    #[inline(always)]
    pub fn cal_counter1(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, ClkCalCnt1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            ClkCalCnt1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Reset clock calibration logic for window mode.  This can be used to recover from unexpected conditions, such as no clock present on counter #1.\nSet this bit only when CLK_CAL_TEST.CAL_WINDOW_SEL=1 (window mode).  It takes 3 clock cycles for reset to propagate."]
    #[inline(always)]
    pub fn cal_reset(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ClkCalCnt1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,ClkCalCnt1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Status bit indicating that a posedge was detected by counter #1.  If this bit never asserts, there is no clock on counter #1 and CAL_COUNTER_DONE will stay low indefinitely.  This can be recovered with CAL_RESET."]
    #[inline(always)]
    pub fn cal_clk1_present(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkCalCnt1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,ClkCalCnt1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Status bit indicating that the internal counter #1 is finished counting and CLK_CAL_CNT2.COUNTER stopped counting up"]
    #[inline(always)]
    pub fn cal_counter_done(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkCalCnt1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,ClkCalCnt1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkCalCnt1 {
    #[inline(always)]
    fn default() -> ClkCalCnt1 {
        <crate::RegValueT<ClkCalCnt1_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkCalCnt2_SPEC;
impl crate::sealed::RegSpec for ClkCalCnt2_SPEC {
    type DataType = u32;
}

#[doc = "Clock Calibration Counter 2"]
pub type ClkCalCnt2 = crate::RegValueT<ClkCalCnt2_SPEC>;

impl ClkCalCnt2 {
    #[doc = "Up-counter clocked on fast clock output  #1 (see CLK_OUTPUT_FAST). When CLK_CAL_CNT1.CAL_COUNTER_DONE==1, the counter is stopped and can be read by SW.  Do not read this value unless CAL_COUNTER_DONE==1.  The expected final value is related to the ratio of clock frequencies used for the two counters and the value loaded into counter 1: CLK_CAL_CNT2.COUNTER=(F_cnt2/F_cnt1)*(CLK_CAL_CNT1.COUNTER)"]
    #[inline(always)]
    pub fn cal_counter2(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, ClkCalCnt2_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,ClkCalCnt2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkCalCnt2 {
    #[inline(always)]
    fn default() -> ClkCalCnt2 {
        <crate::RegValueT<ClkCalCnt2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssIntr_SPEC;
impl crate::sealed::RegSpec for SrssIntr_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Interrupt Register"]
pub type SrssIntr = crate::RegValueT<SrssIntr_SPEC>;

impl SrssIntr {
    #[doc = "WDT Interrupt Request.  This bit is set each time WDT_COUNTR==WDT_MATCH.  W1C also feeds the watch dog.  Missing 2 interrupts in a row will generate a reset.  Due to internal synchronization, it takes 2 SYSCLK cycles to update after a W1C."]
    #[inline(always)]
    pub fn wdt_match(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, SrssIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Clock calibration counter is done.  This field is reset during DEEPSLEEP mode."]
    #[inline(always)]
    pub fn clk_cal(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SrssIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, SrssIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "See additional interrupts in SRSS_AINTR."]
    #[inline(always)]
    pub fn aintr(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SrssIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31, 1, 0, SrssIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for SrssIntr {
    #[inline(always)]
    fn default() -> SrssIntr {
        <crate::RegValueT<SrssIntr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssIntrSet_SPEC;
impl crate::sealed::RegSpec for SrssIntrSet_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Interrupt Set Register"]
pub type SrssIntrSet = crate::RegValueT<SrssIntrSet_SPEC>;

impl SrssIntrSet {
    #[doc = "Set interrupt for low voltage detector WDT_MATCH"]
    #[inline(always)]
    pub fn wdt_match(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SrssIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Set interrupt for clock calibration counter done.  This field is reset during DEEPSLEEP mode."]
    #[inline(always)]
    pub fn clk_cal(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SrssIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,SrssIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssIntrSet {
    #[inline(always)]
    fn default() -> SrssIntrSet {
        <crate::RegValueT<SrssIntrSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssIntrMask_SPEC;
impl crate::sealed::RegSpec for SrssIntrMask_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Interrupt Mask Register"]
pub type SrssIntrMask = crate::RegValueT<SrssIntrMask_SPEC>;

impl SrssIntrMask {
    #[doc = "Mask for watchdog timer.  Clearing this bit will not forward the interrupt to the CPU.  It will not, however, disable the WDT reset generation on 2 missed interrupts.  When WDT resets the chip, it also internally pends an interrupt that survives the reset.  To prevent unintended ISR execution, clear SRSS_INTR.WDT_MATCH before setting this bit."]
    #[inline(always)]
    pub fn wdt_match(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SrssIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for clock calibration done"]
    #[inline(always)]
    pub fn clk_cal(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SrssIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,SrssIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssIntrMask {
    #[inline(always)]
    fn default() -> SrssIntrMask {
        <crate::RegValueT<SrssIntrMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssIntrMasked_SPEC;
impl crate::sealed::RegSpec for SrssIntrMasked_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Interrupt Masked Register"]
pub type SrssIntrMasked = crate::RegValueT<SrssIntrMasked_SPEC>;

impl SrssIntrMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn wdt_match(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,SrssIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn clk_cal(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SrssIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,SrssIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See additional MASKED bits in SRSS_AINTR_MASKED.ADDITIONAL"]
    #[inline(always)]
    pub fn aintr(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SrssIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,SrssIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssIntrMasked {
    #[inline(always)]
    fn default() -> SrssIntrMasked {
        <crate::RegValueT<SrssIntrMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssAintr_SPEC;
impl crate::sealed::RegSpec for SrssAintr_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Additional Interrupt Register"]
pub type SrssAintr = crate::RegValueT<SrssAintr_SPEC>;

impl SrssAintr {
    #[doc = "Interrupt for low voltage detector HVLVD1"]
    #[inline(always)]
    pub fn hvlvd1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interrupt for low voltage detector HVLVD2"]
    #[inline(always)]
    pub fn hvlvd2(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SrssAintr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,SrssAintr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssAintr {
    #[inline(always)]
    fn default() -> SrssAintr {
        <crate::RegValueT<SrssAintr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssAintrSet_SPEC;
impl crate::sealed::RegSpec for SrssAintrSet_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Additional Interrupt Set Register"]
pub type SrssAintrSet = crate::RegValueT<SrssAintrSet_SPEC>;

impl SrssAintrSet {
    #[doc = "Set interrupt for low voltage detector HVLVD1"]
    #[inline(always)]
    pub fn hvlvd1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Set interrupt for low voltage detector HVLVD2"]
    #[inline(always)]
    pub fn hvlvd2(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SrssAintrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,SrssAintrSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssAintrSet {
    #[inline(always)]
    fn default() -> SrssAintrSet {
        <crate::RegValueT<SrssAintrSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssAintrMask_SPEC;
impl crate::sealed::RegSpec for SrssAintrMask_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Additional Interrupt Mask Register"]
pub type SrssAintrMask = crate::RegValueT<SrssAintrMask_SPEC>;

impl SrssAintrMask {
    #[doc = "Mask for low voltage detector HVLVD1"]
    #[inline(always)]
    pub fn hvlvd1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for low voltage detector HVLVD2"]
    #[inline(always)]
    pub fn hvlvd2(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SrssAintrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,SrssAintrMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssAintrMask {
    #[inline(always)]
    fn default() -> SrssAintrMask {
        <crate::RegValueT<SrssAintrMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SrssAintrMasked_SPEC;
impl crate::sealed::RegSpec for SrssAintrMasked_SPEC {
    type DataType = u32;
}

#[doc = "SRSS Additional Interrupt Masked Register"]
pub type SrssAintrMasked = crate::RegValueT<SrssAintrMasked_SPEC>;

impl SrssAintrMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn hvlvd1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn hvlvd2(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SrssAintrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,SrssAintrMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for SrssAintrMasked {
    #[inline(always)]
    fn default() -> SrssAintrMasked {
        <crate::RegValueT<SrssAintrMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BootDlmCtl_SPEC;
impl crate::sealed::RegSpec for BootDlmCtl_SPEC {
    type DataType = u32;
}

#[doc = "Debug Control Register"]
pub type BootDlmCtl = crate::RegValueT<BootDlmCtl_SPEC>;

impl BootDlmCtl {
    #[doc = "A request to ROM_BOOT FW to execute particular code.\nThis field survives some resets, including a system reset:\n* 0 - No request (default).\n* 1 - ROM_BOOT to wait for DLM app (PC=0).\n* 2 - ROM_BOOT to wait for an OEM debug token.\n* 3 - ROM_BOOT to wait for a PROT_FW debug token.\n* 4, 5 - ignored by ROM_BOOT.\n* 6 - ROM_BOOT to launch DLM app which has been downloaded by DFU.\n* 7 - ROM_BOOT to respond to DFU with DLM app status.\nOther: ignored by ROM_BOOT."]
    #[inline(always)]
    pub fn request(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, BootDlmCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,BootDlmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Notify RAM application that input parameters are valid for processing:\n       0 - the input parameters are not available.\n       1 - the input parameters are available (ready) for processing."]
    #[inline(always)]
    pub fn input_avail(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, BootDlmCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,BootDlmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Request the device reset after RAM application complete input parameters processing. This bit is analyzed with APP_INPUT_AVAIL so to take effect write both.\n       0 - No action, the device waits for input parameters.\n       1 - Reset the device after input parameters processing complete."]
    #[inline(always)]
    pub fn reset(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, BootDlmCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,BootDlmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wait for Action.  Set by BootROM when it waits for application or debug certificate to be loaded into the RAM. The bit must be cleared to continue BootROM operation. It is used by the Sys-AP."]
    #[inline(always)]
    pub fn wfa(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, BootDlmCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,BootDlmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for BootDlmCtl {
    #[inline(always)]
    fn default() -> BootDlmCtl {
        <crate::RegValueT<BootDlmCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BootDlmCtl2_SPEC;
impl crate::sealed::RegSpec for BootDlmCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Debug Control Register 2"]
pub type BootDlmCtl2 = crate::RegValueT<BootDlmCtl2_SPEC>;

impl BootDlmCtl2 {
    #[doc = "Address of application descriptor or debug certificate depends on DEBUG_TST_CTL.REQUEST. The application descriptor provides info about RAM application and its parameters layout in the staging area to BootROM and RAM application itself"]
    #[inline(always)]
    pub fn app_ctl(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BootDlmCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BootDlmCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BootDlmCtl2 {
    #[inline(always)]
    fn default() -> BootDlmCtl2 {
        <crate::RegValueT<BootDlmCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BootDlmStatus_SPEC;
impl crate::sealed::RegSpec for BootDlmStatus_SPEC {
    type DataType = u32;
}

#[doc = "Debug Status Register"]
pub type BootDlmStatus = crate::RegValueT<BootDlmStatus_SPEC>;

impl BootDlmStatus {
    #[doc = "RAM application execution status. This status can be read by the debugger using Sys-AP or user application when RAM application completes with system reset. This field survives some resets, including a system reset."]
    #[inline(always)]
    pub fn debug_status(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BootDlmStatus_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BootDlmStatus_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BootDlmStatus {
    #[inline(always)]
    fn default() -> BootDlmStatus {
        <crate::RegValueT<BootDlmStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ResSoftCtl_SPEC;
impl crate::sealed::RegSpec for ResSoftCtl_SPEC {
    type DataType = u32;
}

#[doc = "Soft Reset Trigger Register"]
pub type ResSoftCtl = crate::RegValueT<ResSoftCtl_SPEC>;

impl ResSoftCtl {
    #[doc = "Triggers a soft reset.  The reset clears this bit."]
    #[inline(always)]
    pub fn trigger_soft(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ResSoftCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ResSoftCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ResSoftCtl {
    #[inline(always)]
    fn default() -> ResSoftCtl {
        <crate::RegValueT<ResSoftCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BootStatus_SPEC;
impl crate::sealed::RegSpec for BootStatus_SPEC {
    type DataType = u32;
}

#[doc = "Boot Execution Status Register"]
pub type BootStatus = crate::RegValueT<BootStatus_SPEC>;

impl BootStatus {
    #[doc = "Boot execution status. This status register can be used for communication between ROM_BOOT and User Application. This status can be read by the debugger using Sys-AP or User Application. This field survives some resets, including a system reset."]
    #[inline(always)]
    pub fn debug_status(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BootStatus_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BootStatus_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BootStatus {
    #[inline(always)]
    fn default() -> BootStatus {
        <crate::RegValueT<BootStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BootEntry_SPEC;
impl crate::sealed::RegSpec for BootEntry_SPEC {
    type DataType = u32;
}

#[doc = "Warm Boot Entry Address"]
pub type BootEntry = crate::RegValueT<BootEntry_SPEC>;

impl BootEntry {
    #[doc = "Warm boot entry point. This status register can be used for communication between 2 software application before/after DS-RAM or soft reset. This field survives low voltage resets, including a system reset."]
    #[inline(always)]
    pub fn warm_boot_entry(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BootEntry_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BootEntry_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BootEntry {
    #[inline(always)]
    fn default() -> BootEntry {
        <crate::RegValueT<BootEntry_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHibData_SPEC;
impl crate::sealed::RegSpec for PwrHibData_SPEC {
    type DataType = u32;
}

#[doc = "HIBERNATE Data Register"]
pub type PwrHibData = crate::RegValueT<PwrHibData_SPEC>;

impl PwrHibData {
    #[doc = "Additional data that is retained through a HIBERNATE/WAKEUP sequence that can be used by firmware for any application-specific purpose.  Note that waking up from HIBERNATE using XRES will reset this register."]
    #[inline(always)]
    pub fn hib_data(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        PwrHibData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PwrHibData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrHibData {
    #[inline(always)]
    fn default() -> PwrHibData {
        <crate::RegValueT<PwrHibData_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHibWakeCtl_SPEC;
impl crate::sealed::RegSpec for PwrHibWakeCtl_SPEC {
    type DataType = u32;
}

#[doc = "Hibernate Wakeup Mask Register"]
pub type PwrHibWakeCtl = crate::RegValueT<PwrHibWakeCtl_SPEC>;

impl PwrHibWakeCtl {
    #[doc = "When set, HIBERNATE will wakeup for the assigned source."]
    #[inline(always)]
    pub fn hib_wake_src(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffff,
        1,
        0,
        u32,
        u32,
        PwrHibWakeCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            PwrHibWakeCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "When set, HIBERNATE will wakeup for CSV_BAK detection."]
    #[inline(always)]
    pub fn hib_wake_csv_bak(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, PwrHibWakeCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,PwrHibWakeCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When set, HIBERNATE will wakeup for a pending RTC interrupt."]
    #[inline(always)]
    pub fn hib_wake_rtc(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrHibWakeCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrHibWakeCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When set, HIBERNATE will wakeup for a pending WDT interrupt."]
    #[inline(always)]
    pub fn hib_wake_wdt(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrHibWakeCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrHibWakeCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrHibWakeCtl {
    #[inline(always)]
    fn default() -> PwrHibWakeCtl {
        <crate::RegValueT<PwrHibWakeCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHibWakeCtl2_SPEC;
impl crate::sealed::RegSpec for PwrHibWakeCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Hibernate Wakeup Polarity Register"]
pub type PwrHibWakeCtl2 = crate::RegValueT<PwrHibWakeCtl2_SPEC>;

impl PwrHibWakeCtl2 {
    #[doc = "Each bit selects the polarity for the corresponding HIBERNATE wakeup source.  0: Wakes when unmasked input is 0.\n1: Wakes when unmasked input is 1."]
    #[inline(always)]
    pub fn hib_wake_src(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffff,
        1,
        0,
        u32,
        u32,
        PwrHibWakeCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            PwrHibWakeCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrHibWakeCtl2 {
    #[inline(always)]
    fn default() -> PwrHibWakeCtl2 {
        <crate::RegValueT<PwrHibWakeCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHibWakeCause_SPEC;
impl crate::sealed::RegSpec for PwrHibWakeCause_SPEC {
    type DataType = u32;
}

#[doc = "Hibernate Wakeup Cause Register"]
pub type PwrHibWakeCause = crate::RegValueT<PwrHibWakeCause_SPEC>;

impl PwrHibWakeCause {
    #[doc = "Each bit indicates a HIBERNATE wakeup cause.  For each bit, writing a 1 clears the cause flag."]
    #[inline(always)]
    pub fn hib_wake_src(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffff,
        1,
        0,
        u32,
        u32,
        PwrHibWakeCause_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            PwrHibWakeCause_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Indicates CSV_BAK wakeup cause.  The related fault must be handled before this bit can be cleared."]
    #[inline(always)]
    pub fn hib_wake_csv_bak(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, PwrHibWakeCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,PwrHibWakeCause_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Indicates RTC wakeup cause.  The RTC interrupt must be cleared before this bit can be cleared."]
    #[inline(always)]
    pub fn hib_wake_rtc(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrHibWakeCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrHibWakeCause_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Indicates WDT wakeup cause.  The WDT interrupt must be cleared before this bit can be cleared."]
    #[inline(always)]
    pub fn hib_wake_wdt(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrHibWakeCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrHibWakeCause_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrHibWakeCause {
    #[inline(always)]
    fn default() -> PwrHibWakeCause {
        <crate::RegValueT<PwrHibWakeCause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrCtl_SPEC;
impl crate::sealed::RegSpec for PwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Control"]
pub type PwrCtl = crate::RegValueT<PwrCtl_SPEC>;

impl PwrCtl {
    #[doc = "Current power mode of the device.  Note that this field cannot be read in all power modes on actual silicon."]
    #[inline(always)]
    pub fn power_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        pwr_ctl::PowerMode,
        pwr_ctl::PowerMode,
        PwrCtl_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            pwr_ctl::PowerMode,
            pwr_ctl::PowerMode,
            PwrCtl_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Indicates whether a debug session is active (CDBGPWRUPREQ signal is 1)"]
    #[inline(always)]
    pub fn debug_session(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x1,
        1,
        0,
        pwr_ctl::DebugSession,
        pwr_ctl::DebugSession,
        PwrCtl_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            4,
            0x1,
            1,
            0,
            pwr_ctl::DebugSession,
            pwr_ctl::DebugSession,
            PwrCtl_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Indicates whether certain low power functions are ready.  The low current circuits take longer to startup after XRES, HIBERNATE wakeup, or supply supervision reset wakeup than the normal mode circuits.  HIBERNATE mode may be entered regardless of this bit.\n0: If a low power circuit operation is requested, it will stay in its normal operating mode until it is ready.  If DEEPSLEEP is requested by all processors WFI/WFE, the device will instead enter SLEEP.  When low power circuits are ready, device will automatically enter the originally requested mode.\n1: Normal operation.  DEEPSLEEP and low power circuits operate as requested in other registers."]
    #[inline(always)]
    pub fn lpm_ready(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, PwrCtl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, PwrCtl_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for PwrCtl {
    #[inline(always)]
    fn default() -> PwrCtl {
        <crate::RegValueT<PwrCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod pwr_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PowerMode_SPEC;
    pub type PowerMode = crate::EnumBitfieldStruct<u8, PowerMode_SPEC>;
    impl PowerMode {
        #[doc = "System is resetting."]
        pub const RESET: Self = Self::new(0);

        #[doc = "At least one CPU is running."]
        pub const ACTIVE: Self = Self::new(1);

        #[doc = "No CPUs are running.  Peripherals may be running."]
        pub const SLEEP: Self = Self::new(2);

        #[doc = "Main high-frequency clock is off; low speed clocks are available.  Communication interface clocks may be present."]
        pub const DEEPSLEEP: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct DebugSession_SPEC;
    pub type DebugSession = crate::EnumBitfieldStruct<u8, DebugSession_SPEC>;
    impl DebugSession {
        #[doc = "No debug session active"]
        pub const NO_SESSION: Self = Self::new(0);

        #[doc = "Debug session is active.  Power modes behave differently to keep the debug session active, and current consumption may be higher than datasheet specification."]
        pub const SESSION_ACTIVE: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrCtl2_SPEC;
impl crate::sealed::RegSpec for PwrCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Control 2"]
pub type PwrCtl2 = crate::RegValueT<PwrCtl2_SPEC>;

impl PwrCtl2 {
    #[doc = "Explicitly disable the linear Core Regulator.  Write zero for Traveo II devices.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: Linear Core Regulator is not explicitly disabled.  Hardware disables it automatically for internal sequences, including for DEEPSLEEP, HIBERNATE, and XRES low power modes.\n1: Linear Core Regulator is explicitly disabled.  Only use this for special cases when another source supplies vccd during ACTIVE and SLEEP modes.  This setting is only legal when another source supplies vccd, but there is no special hardware protection for this case."]
    #[inline(always)]
    pub fn linreg_dis(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Status of the linear Core Regulator."]
    #[inline(always)]
    pub fn linreg_ok(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Control the power mode of the Linear Regulator.  The value in this register is ignored and normal mode is used until LPM_READY==1.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: Linear Regulator operates in normal mode.\n1: Linear Regulator operates in low power mode.  Load current capability is reduced, and firmware must ensure the current is kept within the limit."]
    #[inline(always)]
    pub fn linreg_lpmode(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Explicity disable the DeepSleep regulator, including circuits shared with the Active Regulator.  This register must not be set except as part of an Infineon-provided sequence or API.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: DeepSleep Regulator is not explicitly disabled.  This is the normal setting, and hardware automatically controls the DeepSleep regulator for most sequences, including for HIBERNATE and XRES low power modes.  This setting must be used if the Active Linear Regulator is used, because some circuitry is shared.\n1: DeepSleep Regulator is explicitly disabled.  Only use this for special cases as part of an Infineon-provided handoff to another supply source.  For example, this setting may be used when another source supplies vccdpslp during DEEPSLEEP mode and the Active Linear Regulator is not usedfor ACTIVE/SLEEP modes."]
    #[inline(always)]
    pub fn dpslp_reg_dis(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Explicitly disable the Retention regulator.  This field should normally be zero, except for special sequences provided by Infineon to use a different regulator.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: Retention Regulator is not explicitly disabled.  Hardware disables it automatically for internal sequences, including for HIBERNATE and XRES low power modes.  Hardware keeps the Retention Regulator enabled during ACTIVE/SLEEP modes, so it is ready to enter DEEPSLEEP at any time.\n1: Retention Regulator is explicitly disabled.  Only use this for special cases when another source supplies vccret during DEEPSLEEP mode.  This setting is only legal when another source supplies vccret, but there is no special hardware protection for this case."]
    #[inline(always)]
    pub fn ret_reg_dis(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Explicitly disable the Nwell regulator.  This register should normally be zero, except for special sequences provided by Infineon to use a different regulator.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: Nwell Regulator is on.  Hardware disables it automatically for internal sequences, including for HIBERNATE and XRES low power modes.  Hardware keeps the Nwell Regulator enabled during ACTIVE/SLEEP modes, so it is ready to enter DEEPSLEEP at any time.\n1: Nwell Regulator is explicitly disabled.  Only use this for special cases when another source supplies vnwell during DEEPSLEEP mode.  This setting is only legal when another source supplies vnwell, but there is no special hardware protection for this case."]
    #[inline(always)]
    pub fn nwell_reg_dis(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn refv_dis(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates that the normal mode of the voltage reference is ready."]
    #[inline(always)]
    pub fn refv_ok(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Disable the voltage reference buffer.  Firmware should only disable the buffer when there is no connected circuit that is using it.  SRSS circuits that require it are the PLL and ECO.  A particular product may have circuits outside the SRSS that use the buffer.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn refvbuf_dis(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates that the voltage reference buffer is ready.  Due to synchronization delays, it may take two IMO clock cycles for hardware to clear this bit after asserting REFVBUF_DIS=1."]
    #[inline(always)]
    pub fn refvbuf_ok(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn refi_dis(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates that the current reference is ready.  Due to synchronization delays, it may take two IMO clock cycles for hardware to clear this bit after asserting REFI_DIS=1."]
    #[inline(always)]
    pub fn refi_ok(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Control the power mode of the reference current generator.  The value in this register is ignored and normal mode is used until LPM_READY==1.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: Current reference generator operates in normal mode.\n1: Current reference generator operates in low power mode.  Response time is reduced to save current."]
    #[inline(always)]
    pub fn refi_lpmode(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Control the power mode of the POR/BOD circuits.  The value in this register is ignored and normal mode is used until LPM_READY==1.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: POR/BOD circuits operate in normal mode.\n1: POR/BOD circuits operate in low power mode.  Response time is reduced to save current."]
    #[inline(always)]
    pub fn porbod_lpmode(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Control the circuit-level power mode of the Bandgap Reference circuits for higher operating modes than DEEPSLEEP.   This selects a second set of bandgap voltage and current generation circuits that are optimized for low current consumption.  The low current circuits are automatically used in DEEPSLEEP mode regardless of this bit.  The value in this register is ignored and higher-current mode is used until LPM_READY==1.   After this bit is set, the Active Reference circuit can be disabled to reduce current (ACT_REF_DIS=0).    Firmware is responsible to enable the Active Reference and ensure ACT_REF_OK==1 before changing back to higher current mode.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: Bandgap Reference uses the normal settings.\n1: Bandgap Reference uses the low power DeepSleep circuits.  Power supply rejection is reduced to save current."]
    #[inline(always)]
    pub fn bgref_lpmode(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Controls whether mode and state of GPIOs and SIOs in the system are frozen.  This is intended to be used as part of the DEEPSLEEP-RAM and DEEPSLEEP-OFF entry and exit sequences.  It is set by HW while entering DEEPSLEEP-RAM and DEEPSLEEP-OFF modes.   Writing a 1 clears freeze and GPIOs and SIOs resume normal operation."]
    #[inline(always)]
    pub fn freeze_dpslp(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Bypass level shifter inside the PLL.  Unused, if no PLL is present in the product. Note that this only applies to PLL200M.\n0: Do not bypass the level shifter.  This setting is ok for all operational modes and vccd target voltage.\n1: Bypass the level shifter.  This may reduce jitter on the PLL output clock, but can only be used when vccd is targeted to 1.1V nominal.  Otherwise, it can result in clock degradation and static current."]
    #[inline(always)]
    pub fn pll_ls_bypass(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for PwrCtl2 {
    #[inline(always)]
    fn default() -> PwrCtl2 {
        <crate::RegValueT<PwrCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHibernate_SPEC;
impl crate::sealed::RegSpec for PwrHibernate_SPEC {
    type DataType = u32;
}

#[doc = "HIBERNATE Mode Register"]
pub type PwrHibernate = crate::RegValueT<PwrHibernate_SPEC>;

impl PwrHibernate {
    #[doc = "Contains a 8-bit token that is retained through a HIBERNATE/WAKEUP sequence that can be used by firmware to differentiate WAKEUP from a general RESET event.  Note that waking up from HIBERNATE using XRES will reset this register."]
    #[inline(always)]
    pub fn token(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, PwrHibernate_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This byte must be set to 0x3A for FREEZE or HIBERNATE fields to operate.  Any other value in this register will cause FREEZE/HIBERNATE to have no effect, except as noted in the FREEZE description."]
    #[inline(always)]
    pub fn unlock(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, PwrHibernate_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Controls whether mode and state of GPIOs and SIOs in the system are frozen.  This is intended to be used as part of the HIBERNATE entry and exit sequences.  When entering HIBERNATE mode, the first write instructs DEEPSLEEP peripherals that they cannot ignore the upcoming freeze command.  This occurs even in the illegal condition where UNLOCK is not set.  If UNLOCK and HIBERNATE are properly set, the IOs actually freeze on the second write.  Supply supervision is disabled during HIBERNATE mode.  HIBERNATE peripherals ignore resets (excluding XRES) while FREEZE==1."]
    #[inline(always)]
    pub fn freeze(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrHibernate_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mask_hibalarm(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, PwrHibernate_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mask_hibwdt(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, PwrHibernate_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn polarity_hibpin(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, PwrHibernate_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mask_hibpin(
        self,
    ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, PwrHibernate_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0xf,1,0,u8,u8,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Power mode when wakeups are sensitive.  The default of this field is 0 for software compatibility with other products.  It is recommended to set this field to 1 for new/updated software.\n0: Wakeups are sensitive only during HIBERNATE mode.  A wakeup pulse that comes just before HIBERNATE entry may be missed.  Backward compatible.\n1: Wakeups are sensitive in HIBERNATE and higher modes.  Before entering HIBERNATE, software must clear all unmasked, pending wakeups in PWR_HIB_WAKE_CAUSE register.  An unmasked, pending wakeup causes HIBERNATE wakeup, even if it was pending from before HIBERNATE entry.  This prevents missed wakeups."]
    #[inline(always)]
    pub fn sense_mode(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, PwrHibernate_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Hibernate disable bit.\n0: Normal operation, HIBERNATE works as described\n1: Further writes to this register are ignored\nNote: This bit is a write-once bit until the next reset.  Avoid changing any other bits in this register while disabling HIBERNATE mode.  Also, it is recommended to clear the UNLOCK code, if it was previously written.."]
    #[inline(always)]
    pub fn hibernate_disable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrHibernate_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Firmware sets this bit to enter HIBERNATE mode.  The system will enter HIBERNATE mode immediately after writing to this bit and will wakeup only in response to XRES or WAKEUP.  Both UNLOCK and FREEZE must have been set correctly in a previous write operations.  Otherwise, it will not enter HIBERNATE.  External supplies must have been stable for 250us before entering HIBERNATE mode."]
    #[inline(always)]
    pub fn hibernate(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrHibernate_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrHibernate_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrHibernate {
    #[inline(always)]
    fn default() -> PwrHibernate {
        <crate::RegValueT<PwrHibernate_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrBuckCtl_SPEC;
impl crate::sealed::RegSpec for PwrBuckCtl_SPEC {
    type DataType = u32;
}

#[doc = "Buck Control Register"]
pub type PwrBuckCtl = crate::RegValueT<PwrBuckCtl_SPEC>;

impl PwrBuckCtl {
    #[doc = "Voltage output selection for vccbuck1 output.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.  When increasing the voltage, it can take up to 200us for the output voltage to settle.  When decreasing the voltage, the settling time depends on the load current.\n0: 0.85V\n1: 0.875V\n2: 0.90V\n3: 1.0V (SISO-MC), 0.95V (SISO-LC, SIMO-LC)\n4: 1.05V\n5: 1.10V\n6: 1.15V\n7: 1.20V"]
    #[inline(always)]
    pub fn buck_out1_sel(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, PwrBuckCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,PwrBuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for buck converter.    This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn buck_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrBuckCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrBuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for vccbuck1 output.  The value in this register is ignored unless PWR_BUCK_CTL.BUCK_EN==1.    This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.  The regulator takes up to 600us to charge the external capacitor.  If there is additional load current while charging, this will increase the startup time.  The TRM specifies the required sequence when transitioning vccd from the LDO to SIMO Buck output #1."]
    #[inline(always)]
    pub fn buck_out1_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrBuckCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrBuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrBuckCtl {
    #[inline(always)]
    fn default() -> PwrBuckCtl {
        <crate::RegValueT<PwrBuckCtl_SPEC> as RegisterValue<_>>::new(5)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrBuckCtl2_SPEC;
impl crate::sealed::RegSpec for PwrBuckCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Buck Control Register 2"]
pub type PwrBuckCtl2 = crate::RegValueT<PwrBuckCtl2_SPEC>;

impl PwrBuckCtl2 {
    #[doc = "Voltage output selection for vccbuck2 output.  When increasing the voltage, it can take up to 200us for the output voltage to settle.  When decreasing the voltage, the settling time depends on the load current.\n0: 1.15V\n1: 1.20V\n2: 1.25V\n3: 1.30V\n4: 1.35V\n5: 1.40V\n6: 1.45V\n7: 1.50V"]
    #[inline(always)]
    pub fn buck_out2_sel(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, PwrBuckCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,PwrBuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Hardware control for vccbuck2 output.  When this bit is set, the value in BUCK_OUT2_EN is ignored and a hardware signal is used instead.  If the product has supporting hardware, it can directly control the enable signal for vccbuck2.  The same charging time in BUCK_OUT2_EN applies."]
    #[inline(always)]
    pub fn buck_out2_hw_sel(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrBuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrBuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for vccbuck2 output.  The value in this register is ignored unless PWR_BUCK_CTL.BUCK_EN==1.  The regulator takes up to 600us to charge the external capacitor.  If there is additional load current while charging, this will increase the startup time."]
    #[inline(always)]
    pub fn buck_out2_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrBuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrBuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrBuckCtl2 {
    #[inline(always)]
    fn default() -> PwrBuckCtl2 {
        <crate::RegValueT<PwrBuckCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrSsvCtl_SPEC;
impl crate::sealed::RegSpec for PwrSsvCtl_SPEC {
    type DataType = u32;
}

#[doc = "Supply Supervision Control Register"]
pub type PwrSsvCtl = crate::RegValueT<PwrSsvCtl_SPEC>;

impl PwrSsvCtl {
    #[doc = "Selects the voltage threshold for BOD on vddd.  The BOD does not reliably monitor the supply during the transition.\n0: vddd<2.7V\n1: vddd<3.0V"]
    #[inline(always)]
    pub fn bodvddd_vsel(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for BOD on vddd.  This cannot be disabled during normal operation."]
    #[inline(always)]
    pub fn bodvddd_enable(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects the voltage threshold for BOD on vdda.  Ensure BODVDDA_ENABLE==0 before changing this setting to prevent false triggers.\n0: vdda<2.7V\n1: vdda<3.0V"]
    #[inline(always)]
    pub fn bodvdda_vsel(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Action taken when the BOD on vdda triggers."]
    #[inline(always)]
    pub fn bodvdda_action(
        self,
    ) -> crate::common::RegisterField<
        6,
        0x3,
        1,
        0,
        pwr_ssv_ctl::BodvddaAction,
        pwr_ssv_ctl::BodvddaAction,
        PwrSsvCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            6,
            0x3,
            1,
            0,
            pwr_ssv_ctl::BodvddaAction,
            pwr_ssv_ctl::BodvddaAction,
            PwrSsvCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Enable for BOD on vdda.  BODVDDA_ACTION will be triggered when the BOD is disabled.  If no action is desired when disabling, firmware must first write BODVDDA_ACTION=NOTHING in a separate write cycle."]
    #[inline(always)]
    pub fn bodvdda_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for BOD on vccd.  This cannot be disabled during normal operation."]
    #[inline(always)]
    pub fn bodvccd_enable(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects the voltage threshold for OVD on vddd.  The OVD does not reliably monitor the supply during the transition.\n0: vddd>5.5V\n1: vddd>5.0V"]
    #[inline(always)]
    pub fn ovdvddd_vsel(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for OVD on vddd.  This cannot be disabled during normal operation."]
    #[inline(always)]
    pub fn ovdvddd_enable(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects the voltage threshold for OVD on vdda.  Ensure OVDVDDA_ENABLE==0 before changing this setting to prevent false triggers\n0: vddd>5.5V\n1: vddd>5.0V"]
    #[inline(always)]
    pub fn ovdvdda_vsel(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Action taken when the OVD on vdda triggers."]
    #[inline(always)]
    pub fn ovdvdda_action(
        self,
    ) -> crate::common::RegisterField<
        22,
        0x3,
        1,
        0,
        pwr_ssv_ctl::OvdvddaAction,
        pwr_ssv_ctl::OvdvddaAction,
        PwrSsvCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            22,
            0x3,
            1,
            0,
            pwr_ssv_ctl::OvdvddaAction,
            pwr_ssv_ctl::OvdvddaAction,
            PwrSsvCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Enable for OVD on vdda."]
    #[inline(always)]
    pub fn ovdvdda_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for OVD on vccd.  This cannot be disabled during normal operation."]
    #[inline(always)]
    pub fn ovdvccd_enable(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, PwrSsvCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,PwrSsvCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrSsvCtl {
    #[inline(always)]
    fn default() -> PwrSsvCtl {
        <crate::RegValueT<PwrSsvCtl_SPEC> as RegisterValue<_>>::new(134744072)
    }
}
pub mod pwr_ssv_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct BodvddaAction_SPEC;
    pub type BodvddaAction = crate::EnumBitfieldStruct<u8, BodvddaAction_SPEC>;
    impl BodvddaAction {
        #[doc = "No action"]
        pub const NOTHING: Self = Self::new(0);

        #[doc = "Generate a fault"]
        pub const FAULT: Self = Self::new(1);

        #[doc = "Reset the chip"]
        pub const RESET: Self = Self::new(2);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct OvdvddaAction_SPEC;
    pub type OvdvddaAction = crate::EnumBitfieldStruct<u8, OvdvddaAction_SPEC>;
    impl OvdvddaAction {
        #[doc = "No action"]
        pub const NOTHING: Self = Self::new(0);

        #[doc = "Generate a fault"]
        pub const FAULT: Self = Self::new(1);

        #[doc = "Reset the chip"]
        pub const RESET: Self = Self::new(2);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrSsvStatus_SPEC;
impl crate::sealed::RegSpec for PwrSsvStatus_SPEC {
    type DataType = u32;
}

#[doc = "Supply Supervision Status Register"]
pub type PwrSsvStatus = crate::RegValueT<PwrSsvStatus_SPEC>;

impl PwrSsvStatus {
    #[doc = "BOD indicates vddd is ok.  This will always read 1, because a detected brownout will reset the chip."]
    #[inline(always)]
    pub fn bodvddd_ok(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "BOD indicates vdda is ok."]
    #[inline(always)]
    pub fn bodvdda_ok(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "BOD indicates vccd is ok.  This will always read 1, because a detected brownout will reset the chip."]
    #[inline(always)]
    pub fn bodvccd_ok(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "OVD indicates vddd is ok.  This will always read 1, because a detected over-voltage condition will reset the chip."]
    #[inline(always)]
    pub fn ovdvddd_ok(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "OVD indicates vdda is ok."]
    #[inline(always)]
    pub fn ovdvdda_ok(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "OVD indicates vccd is ok.    This will always read 1, because a detected over-over-voltage condition will reset the chip."]
    #[inline(always)]
    pub fn ovdvccd_ok(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "OCD indicates the current drawn from the linear Active Regulator is ok.  This will always read 1, because a detected over-current condition will reset the chip."]
    #[inline(always)]
    pub fn ocd_act_linreg_ok(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "OCD indicates the current drawn from the linear DeepSleep Regulator is ok.    This will always read 1, because a detected over-current condition will reset the chip."]
    #[inline(always)]
    pub fn ocd_dpslp_reg_ok(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrSsvStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,PwrSsvStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrSsvStatus {
    #[inline(always)]
    fn default() -> PwrSsvStatus {
        <crate::RegValueT<PwrSsvStatus_SPEC> as RegisterValue<_>>::new(197893)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrLvdCtl_SPEC;
impl crate::sealed::RegSpec for PwrLvdCtl_SPEC {
    type DataType = u32;
}

#[doc = "High Voltage / Low Voltage Detector (HVLVD) Configuration Register"]
pub type PwrLvdCtl = crate::RegValueT<PwrLvdCtl_SPEC>;

impl PwrLvdCtl {
    #[doc = "Threshold selection for HVLVD1.  Disable the detector (HVLVD1_EN=0) before changing the threshold.\n0: rise=1.225V (nom), fall=1.2V (nom)\n1: rise=1.425V (nom), fall=1.4V (nom)\n2: rise=1.625V (nom), fall=1.6V (nom)\n3: rise=1.825V (nom), fall=1.8V (nom)\n4: rise=2.025V (nom), fall=2V (nom)\n5: rise=2.125V (nom), fall=2.1V (nom)\n6: rise=2.225V (nom), fall=2.2V (nom)\n7: rise=2.325V (nom), fall=2.3V (nom)\n8: rise=2.425V (nom), fall=2.4V (nom)\n9: rise=2.525V (nom), fall=2.5V (nom)\n10: rise=2.625V (nom), fall=2.6V (nom)\n11: rise=2.725V (nom), fall=2.7V (nom)\n12: rise=2.825V (nom), fall=2.8V (nom)\n13: rise=2.925V (nom), fall=2.9V (nom)\n14: rise=3.025V (nom), fall=3.0V (nom)\n15: rise=3.125V (nom), fall=3.1V (nom)"]
    #[inline(always)]
    pub fn hvlvd1_tripsel(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Source selection for HVLVD1"]
    #[inline(always)]
    pub fn hvlvd1_srcsel(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        pwr_lvd_ctl::Hvlvd1Srcsel,
        pwr_lvd_ctl::Hvlvd1Srcsel,
        PwrLvdCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            pwr_lvd_ctl::Hvlvd1Srcsel,
            pwr_lvd_ctl::Hvlvd1Srcsel,
            PwrLvdCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Enable HVLVD1 voltage monitor.  HVLVD1 does not function during DEEPSLEEP, but it automatically returns to its configured setting after DEEPSLEEP wakeup.  Do not change other HVLVD1 settings when enabled."]
    #[inline(always)]
    pub fn hvlvd1_en(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn hvlvd1_tripsel_ht(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrLvdCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Keep HVLVD1 voltage monitor enabled during DEEPSLEEP mode.  This field is only used when HVLVD1_EN_HT==1."]
    #[inline(always)]
    pub fn hvlvd1_dpslp_en_ht(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14,1,0,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable HVLVD1 voltage monitor.  This detector monitors vddd only.  Do not change other HVLVD1 settings when enabled."]
    #[inline(always)]
    pub fn hvlvd1_en_ht(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sets which edge(s) will trigger an action when the threshold is crossed."]
    #[inline(always)]
    pub fn hvlvd1_edge_sel(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x3,
        1,
        0,
        pwr_lvd_ctl::Hvlvd1EdgeSel,
        pwr_lvd_ctl::Hvlvd1EdgeSel,
        PwrLvdCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x3,
            1,
            0,
            pwr_lvd_ctl::Hvlvd1EdgeSel,
            pwr_lvd_ctl::Hvlvd1EdgeSel,
            PwrLvdCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Action taken when the threshold is crossed in the programmed directions(s)"]
    #[inline(always)]
    pub fn hvlvd1_action(
        self,
    ) -> crate::common::RegisterField<
        18,
        0x1,
        1,
        0,
        pwr_lvd_ctl::Hvlvd1Action,
        pwr_lvd_ctl::Hvlvd1Action,
        PwrLvdCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            18,
            0x1,
            1,
            0,
            pwr_lvd_ctl::Hvlvd1Action,
            pwr_lvd_ctl::Hvlvd1Action,
            PwrLvdCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrLvdCtl {
    #[inline(always)]
    fn default() -> PwrLvdCtl {
        <crate::RegValueT<PwrLvdCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod pwr_lvd_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Hvlvd1Srcsel_SPEC;
    pub type Hvlvd1Srcsel = crate::EnumBitfieldStruct<u8, Hvlvd1Srcsel_SPEC>;
    impl Hvlvd1Srcsel {
        #[doc = "Select VDDD"]
        pub const VDDD: Self = Self::new(0);

        #[doc = "Select AMUXBUSA (VDDD branch)"]
        pub const AMUXBUSA: Self = Self::new(1);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(2);

        #[doc = "N/A"]
        pub const VDDIO: Self = Self::new(3);

        #[doc = "Select AMUXBUSB (VDDD branch)"]
        pub const AMUXBUSB: Self = Self::new(4);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Hvlvd1EdgeSel_SPEC;
    pub type Hvlvd1EdgeSel = crate::EnumBitfieldStruct<u8, Hvlvd1EdgeSel_SPEC>;
    impl Hvlvd1EdgeSel {
        #[doc = "Disabled"]
        pub const DISABLE: Self = Self::new(0);

        #[doc = "Rising edge"]
        pub const RISING: Self = Self::new(1);

        #[doc = "Falling edge"]
        pub const FALLING: Self = Self::new(2);

        #[doc = "Both rising and falling edges"]
        pub const BOTH: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Hvlvd1Action_SPEC;
    pub type Hvlvd1Action = crate::EnumBitfieldStruct<u8, Hvlvd1Action_SPEC>;
    impl Hvlvd1Action {
        #[doc = "Generate an interrupt"]
        pub const INTERRUPT: Self = Self::new(0);

        #[doc = "Generate a fault"]
        pub const FAULT: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrLvdCtl2_SPEC;
impl crate::sealed::RegSpec for PwrLvdCtl2_SPEC {
    type DataType = u32;
}

#[doc = "High Voltage / Low Voltage Detector (HVLVD) Configuration Register #2"]
pub type PwrLvdCtl2 = crate::RegValueT<PwrLvdCtl2_SPEC>;

impl PwrLvdCtl2 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn hvlvd2_tripsel_ht(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrLvdCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,PwrLvdCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Keep HVLVD2 voltage monitor enabled during DEEPSLEEP mode.  This field is only used when HVLVD1_EN_HT==1."]
    #[inline(always)]
    pub fn hvlvd2_dpslp_en_ht(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, PwrLvdCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14,1,0,PwrLvdCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable HVLVD2 voltage monitor.  This detector monitors vddd only.  Do not change other HVLVD2 settings when enabled."]
    #[inline(always)]
    pub fn hvlvd2_en_ht(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, PwrLvdCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,PwrLvdCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sets which edge(s) will trigger an action when the threshold is crossed."]
    #[inline(always)]
    pub fn hvlvd2_edge_sel(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x3,
        1,
        0,
        pwr_lvd_ctl2::Hvlvd2EdgeSel,
        pwr_lvd_ctl2::Hvlvd2EdgeSel,
        PwrLvdCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x3,
            1,
            0,
            pwr_lvd_ctl2::Hvlvd2EdgeSel,
            pwr_lvd_ctl2::Hvlvd2EdgeSel,
            PwrLvdCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Action taken when the threshold is crossed in the programmed directions(s)"]
    #[inline(always)]
    pub fn hvlvd2_action(
        self,
    ) -> crate::common::RegisterField<
        18,
        0x1,
        1,
        0,
        pwr_lvd_ctl2::Hvlvd2Action,
        pwr_lvd_ctl2::Hvlvd2Action,
        PwrLvdCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            18,
            0x1,
            1,
            0,
            pwr_lvd_ctl2::Hvlvd2Action,
            pwr_lvd_ctl2::Hvlvd2Action,
            PwrLvdCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrLvdCtl2 {
    #[inline(always)]
    fn default() -> PwrLvdCtl2 {
        <crate::RegValueT<PwrLvdCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod pwr_lvd_ctl2 {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Hvlvd2EdgeSel_SPEC;
    pub type Hvlvd2EdgeSel = crate::EnumBitfieldStruct<u8, Hvlvd2EdgeSel_SPEC>;
    impl Hvlvd2EdgeSel {
        #[doc = "Disabled"]
        pub const DISABLE: Self = Self::new(0);

        #[doc = "Rising edge"]
        pub const RISING: Self = Self::new(1);

        #[doc = "Falling edge"]
        pub const FALLING: Self = Self::new(2);

        #[doc = "Both rising and falling edges"]
        pub const BOTH: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Hvlvd2Action_SPEC;
    pub type Hvlvd2Action = crate::EnumBitfieldStruct<u8, Hvlvd2Action_SPEC>;
    impl Hvlvd2Action {
        #[doc = "Generate an interrupt"]
        pub const INTERRUPT: Self = Self::new(0);

        #[doc = "Generate a fault"]
        pub const FAULT: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrReghcCtl_SPEC;
impl crate::sealed::RegSpec for PwrReghcCtl_SPEC {
    type DataType = u32;
}

#[doc = "REGHC Control Register"]
pub type PwrReghcCtl = crate::RegValueT<PwrReghcCtl_SPEC>;

impl PwrReghcCtl {
    #[doc = "REGHC control mode:\n0: external transistor connected,\n1: external PMIC connected"]
    #[inline(always)]
    pub fn reghc_mode(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Setting for DRV_VOUT pin for PMIC mode.  See REGHC_VADJ for calculation of vadj.\n2\'b00: DRV_VOUT=vccd*0.9/vadj;\n2\'b01: DRV_VOUT=vccd*0.8/vadj;\n2\'b10: DRV_VOUT=vccd*0.6/vadj;\n2\'b11: DRV_VOUT=vccd"]
    #[inline(always)]
    pub fn reghc_pmic_drv_vout(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, PwrReghcCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Regulator output trim according to the formula vadj=(1.020V + REGHC_VADJ*0.005V).  The default is 1.1V.  For transistor mode, REGHC will dynamically adjust DRV_VOUT so the supply targets the vadj voltage.  For PMIC mode, see REGHC_PMIC_DRV_VOUT."]
    #[inline(always)]
    pub fn reghc_vadj(
        self,
    ) -> crate::common::RegisterField<4, 0x1f, 1, 0, u8, u8, PwrReghcCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x1f,1,0,u8,u8,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "For REGHC external PMIC mode, controls whether hardware sequencer keeps the internal Active Linear Regulator enabled to improve supply supervision of vccd.  When using this feature, if the PMIC fails to keep vccd above the internal regulator target, then the internal regulator will attempt to recover vccd.  If the regulator current is too high, the regulator triggers an over-current detector (OCD) reset.\n0: Internal Active Linear Regulator disabled after PMIC enabled.  OCD is disabled.;\n1: Internal Active Linear Regulator kept enabled.  See datasheet for minimum PMIC vccd input to prevent OCD."]
    #[inline(always)]
    pub fn reghc_pmic_use_linreg(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Controls whether hardware sequencer enables reset voltage adjustment circuit when enabling a PMIC."]
    #[inline(always)]
    pub fn reghc_pmic_use_radj(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reset voltage adjustment for PMIC as a factor (Vfbk/Vref) where Vfbk is the feedback voltage and Vref is the PMIC internal reference.  The reset voltage adjustment circuit is enabled by the hardware sequencer if REGHC_PMIC_USE_RADJ=1.  PMIC have Vref of 0.8V or 0.9V, and the resulting reset voltage (Vreset) are precalculated in the table below:\n3\'b000: Vfbk/Vref=1.0000, Vreset=.800V@(Vref=0.8V), .900V@(Vref=0.9V);\n3\'b001: Vfbk/Vref=1.0556, Vreset=.844V@(Vref=0.8V), .950V@(Vref=0.9V);\n3\'b010: Vfbk/Vref=1.1111, Vreset=.889V@(Vref=0.8V), 1.000V@(Vref=0.9V);\n3\'b011: Vfbk/Vref=1.1250, Vreset=.900V@(Vref=0.8V), 1.013V@(Vref=0.9V);\n3\'b100: Vfbk/Vref=1.1667, Vreset=.933V@(Vref=0.8V), 1.050V@(Vref=0.9V);\n3\'b101: Vfbk/Vref=1.1875, Vreset=.950V@(Vref=0.8V), 1.069V@(Vref=0.9V);\n3\'b110: Vfbk/Vref=1.2500, Vreset=1.000V@(Vref=0.8V), 1.125V@(Vref=0.9V);\n3\'b111: Vfbk/Vref=1.3125, Vreset=1.050V@(Vref=0.8V), 1.181V@(Vref=0.9V);"]
    #[inline(always)]
    pub fn reghc_pmic_radj(
        self,
    ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, PwrReghcCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<12,0x7,1,0,u8,u8,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Output enable for PMIC enable pin.  Set this bit high to enable the driver on this pin."]
    #[inline(always)]
    pub fn reghc_pmic_ctl_outen(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Polarity used to enable the PMIC.  The sequencer uses REGHC_PMIC_CTL_POLARITY to enable the PMIC, and it uses the complement to disable the PMIC."]
    #[inline(always)]
    pub fn reghc_pmic_ctl_polarity(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Input buffer enable for PMIC status input.  Set this bit high to enable the input receiver."]
    #[inline(always)]
    pub fn reghc_pmic_status_inen(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "The polarity used to trigger a reset action based on the PMIC status input.  The reset system triggers a reset when the unmasked PMIC status matches this value."]
    #[inline(always)]
    pub fn reghc_pmic_status_polarity(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wait count in 4us steps after PMIC status ok.  This is used by the hardware sequencer to allow additional settling time before disabling the internal regulator.  The LSB is 32 IMO periods which results in a nominal LSB step of 4us."]
    #[inline(always)]
    pub fn reghc_pmic_status_wait(
        self,
    ) -> crate::common::RegisterField<20, 0x3ff, 1, 0, u16, u16, PwrReghcCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0x3ff,1,0,u16,u16,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn reghc_trans_use_ocd(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Indicates the REGHC has been configured.  This is used to know if REGHC should be enabled in response to a debug power up request.  Do not change REGHC settings after this bit is set high."]
    #[inline(always)]
    pub fn reghc_configured(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrReghcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrReghcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrReghcCtl {
    #[inline(always)]
    fn default() -> PwrReghcCtl {
        <crate::RegValueT<PwrReghcCtl_SPEC> as RegisterValue<_>>::new(1073742084)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrReghcStatus_SPEC;
impl crate::sealed::RegSpec for PwrReghcStatus_SPEC {
    type DataType = u32;
}

#[doc = "REGHC Status Register"]
pub type PwrReghcStatus = crate::RegValueT<PwrReghcStatus_SPEC>;

impl PwrReghcStatus {
    #[doc = "Indicates the state of the REGHC enable/disable sequencer.  This bit is only valid when REGHC_SEQ_BUSY==0.\n0: REGHC sequencer indicates REGHC is disabled.\n1: REGHC sequencer indicates REGHC is enabled."]
    #[inline(always)]
    pub fn reghc_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the over-current detector is operating and the current drawn from REGHC is within limits.  OCD is only a choice for transistor mode, and it is disabled for PMIC mode.\n0: Current measurement exceeds limit or detector is OFF,\n1: Current measurement within limit"]
    #[inline(always)]
    pub fn reghc_ocd_ok(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the REGHC circuit is enabled and operating.  It does not indicate that the voltage and current are within required limits for robust operation.\n0: REGHC circuit is not ready.  This can occur if the REGHC circuit is disabled or if it was recently enabled.\n1: REGHC circuit is enabled and operating."]
    #[inline(always)]
    pub fn reghc_ckt_ok(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn reghc_uv_out(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn reghc_ov_out(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the PMIC status is ok.  This includes polarity adjustment according to REGHC_PMIC_STATUS_POLARITY.\n0: PMIC status is not ok or PMIC input buffer is disabled (REGHC_PMIC_STATUS_INEN==0);\n1: PMIC status input buffer is enabled and indicates ok"]
    #[inline(always)]
    pub fn reghc_pmic_status_ok(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the REGHC enable/disable sequencer is busy transitioning to/from REGHC.\n0: Sequencer is not busy;\n1: Sequencer is busy either enabling or disabling REGHC."]
    #[inline(always)]
    pub fn reghc_seq_busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrReghcStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,PwrReghcStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrReghcStatus {
    #[inline(always)]
    fn default() -> PwrReghcStatus {
        <crate::RegValueT<PwrReghcStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrReghcCtl2_SPEC;
impl crate::sealed::RegSpec for PwrReghcCtl2_SPEC {
    type DataType = u32;
}

#[doc = "REGHC Control Register 2"]
pub type PwrReghcCtl2 = crate::RegValueT<PwrReghcCtl2_SPEC>;

impl PwrReghcCtl2 {
    #[doc = "Timeout while waiting for REGHC_PMIC_STATUS_OK==1 when switching to PMIC.\n0: disables timeout.\n>0: enables timeout of REGHC_PMIC_STATUS_TIMEOUT*128us (nominal, clocked by IMO).  Timeout expiration triggers reset."]
    #[inline(always)]
    pub fn reghc_pmic_status_timeout(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, PwrReghcCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,PwrReghcCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable REGHC.  This bit will not set if REGHC_CONFIGURED==0.  Use PWR_REGHC_STATUS.ENABLED to know the actual status of REGHC.  It will differ from this bit in the following cases:\nA) Do not enter DEEPSLEEP while the sequencer is busy (see PWR_REGHC_STATUS.REGHC_SEQ_BUSY).  The hardware sequencer disables REGHC during DEEPSLEEP entry and enables it upon wakeup.\nB) The debugger requests the chip remain powered up.  Hardware prevents REGHC from disabling when this bit is cleared.  Hardware does not automatically enable REGHC in response to debugger power up request.  If this bit is low when the debugger deasserts the power up request, the hardware sequencer will disable REGHC."]
    #[inline(always)]
    pub fn reghc_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrReghcCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrReghcCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrReghcCtl2 {
    #[inline(always)]
    fn default() -> PwrReghcCtl2 {
        <crate::RegValueT<PwrReghcCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrPmicCtl_SPEC;
impl crate::sealed::RegSpec for PwrPmicCtl_SPEC {
    type DataType = u32;
}

#[doc = "PMIC Control Register"]
pub type PwrPmicCtl = crate::RegValueT<PwrPmicCtl_SPEC>;

impl PwrPmicCtl {
    #[doc = "PMIC reference voltage setting.  This selects the scaling factor used to generate the output voltage (vout) given the feedback voltage (vfb) for the chosen PMIC.  For a PMIC that compares vfb to an internal reference voltage (vref) according to the formula vout=vref/vfb, select that vref below.  For a PMIC that contains an internal resistor divider and expects an unscaled feedback voltage, use the \'No scaling\' choice.\n2\'b00: Scale for vref=0.9V, use PMIC_VADJ to set the vccd target;\n2\'b01: Scale for vref=0.8V, use PMIC_VADJ to set the vccd target;\n2\'b10: Scale for vref=0.6V, use PMIC_VADJ to set the vccd target;\n2\'b11: No scaling, PMIC_VADJ has no effect"]
    #[inline(always)]
    pub fn pmic_vref(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, PwrPmicCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Voltage adjustment output setting.  The lookup table in this field requires the proper setting in PMIC_VREF for the chosen PMIC.  This field has no effect when PMIC_VREF selects no scaling.  The feedback tap point is at a vccd pad inside the chip, so the voltage may be a little higher at the PMIC output.\n0x03: 1.040V, 0x04: 1.049V,\n0x05: 1.057V, 0x06: 1.066V,\n0x07: 1.074V, 0x08: 1.083V,\n0x09: 1.091V, 0x0A: 1.099V,\n0x0B: 1.108V, 0x0C: 1.116V,\n0x0D: 1.125V, 0x0E: 1.133V,\n0x0F: 1.142V, 0x10: 1.150V,\n0x11: 1.158V, 0x12: 1.167V,\n0x13: 1.175V, 0x14: 1.184V,\n0x15: 1.192V, 0x16: 1.201V,\n0x17: 1.209V, 0x18: 1.218V,\n0x19: 1.226V, 0x1A: 1.234V,\n0x1B: 1.243V, 0x1C: 1.251V,\nothers: Illegal.  Behavior is undefined."]
    #[inline(always)]
    pub fn pmic_vadj(
        self,
    ) -> crate::common::RegisterField<4, 0x1f, 1, 0, u8, u8, PwrPmicCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x1f,1,0,u8,u8,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Controls whether hardware sequencer keeps the internal Active Linear Regulator enabled to improve supply supervision of vccd.  When using this feature, if the PMIC fails to keep vccd above the internal regulator target, then the internal regulator will attempt to recover vccd.  If the regulator current is too high, the regulator triggers an over-current detector (OCD) reset.\n0: Internal Active Linear Regulator disabled after PMIC enabled.  OCD is disabled.;\n1: Internal Active Linear Regulator kept enabled.  See datasheet for minimum PMIC vccd input to prevent OCD."]
    #[inline(always)]
    pub fn pmic_use_linreg(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Analog buffer enable on voltage adjust output.  Write this bit depending on the type of PMIC connected:\n0: Bypass buffer.  This connects the resistor divider directly to the output pin.  Use this setting for a PMIC with a high-impedance feedback input, such as those that support a resistor divider on the PCB.  This setting can also be used with a low-impedance PMIC with PMIC_VREF=2\'b11 (no scaling).\n1: Use analog buffer.  This enables an analog buffer between the resistor divider output and the pin.  The buffer can drive a resistor divider on the PCB that feeds into the PMIC feedback input.  This allows targeting a different PMIC reference voltage from PMIC_VREF choices, while still supporting voltage adjustment using the internal divider."]
    #[inline(always)]
    pub fn pmic_vadj_buf_en(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Output enable for PMIC enable pin.  Set this bit high to enable the driver on this pin."]
    #[inline(always)]
    pub fn pmic_ctl_outen(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Polarity used to enable the PMIC.  The sequencer uses PMIC_CTL_POLARITY to enable the PMIC, and it uses the complement to disable the PMIC."]
    #[inline(always)]
    pub fn pmic_ctl_polarity(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Input buffer enable for PMIC status input.  Set this bit high to enable the input receiver."]
    #[inline(always)]
    pub fn pmic_status_inen(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "The polarity used to trigger a reset action based on the PMIC status input.  The reset system triggers a reset when the unmasked PMIC status matches this value."]
    #[inline(always)]
    pub fn pmic_status_polarity(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wait count in 4us steps after PMIC status ok.  This is used by the hardware sequencer to allow additional settling time before disabling the internal regulator.  The LSB is 32 IMO periods which results in a nominal LSB step of 4us."]
    #[inline(always)]
    pub fn pmic_status_wait(
        self,
    ) -> crate::common::RegisterField<20, 0x3ff, 1, 0, u16, u16, PwrPmicCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0x3ff,1,0,u16,u16,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Indicates the PMIC has been configured.  This is used to know if PMIC should be enabled in response to a debug power up request.  Do not change PMIC settings after this bit is set high."]
    #[inline(always)]
    pub fn pmic_configured(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrPmicCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrPmicCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrPmicCtl {
    #[inline(always)]
    fn default() -> PwrPmicCtl {
        <crate::RegValueT<PwrPmicCtl_SPEC> as RegisterValue<_>>::new(260)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrPmicStatus_SPEC;
impl crate::sealed::RegSpec for PwrPmicStatus_SPEC {
    type DataType = u32;
}

#[doc = "PMIC Status Register"]
pub type PwrPmicStatus = crate::RegValueT<PwrPmicStatus_SPEC>;

impl PwrPmicStatus {
    #[doc = "Indicates the state of the PMIC enable/disable sequencer.  This bit is only valid when PMIC_SEQ_BUSY==0.\n0: PMIC sequencer indicates PMIC is disabled.\n1: PMIC sequencer indicates PMIC is enabled."]
    #[inline(always)]
    pub fn pmic_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrPmicStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,PwrPmicStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the PMIC status is ok.  This includes polarity adjustment according to PMIC_STATUS_POLARITY.\n0: PMIC status is not ok or PMIC input buffer is disabled (PMIC_STATUS_INEN==0);\n1: PMIC status input buffer is enabled and indicates ok"]
    #[inline(always)]
    pub fn pmic_status_ok(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, PwrPmicStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,PwrPmicStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the PMIC enable/disable sequencer is busy transitioning to/from PMIC.\n0: Sequencer is not busy;\n1: Sequencer is busy either enabling or disabling PMIC."]
    #[inline(always)]
    pub fn pmic_seq_busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrPmicStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,PwrPmicStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrPmicStatus {
    #[inline(always)]
    fn default() -> PwrPmicStatus {
        <crate::RegValueT<PwrPmicStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrPmicCtl2_SPEC;
impl crate::sealed::RegSpec for PwrPmicCtl2_SPEC {
    type DataType = u32;
}

#[doc = "PMIC Control Register 2"]
pub type PwrPmicCtl2 = crate::RegValueT<PwrPmicCtl2_SPEC>;

impl PwrPmicCtl2 {
    #[doc = "Timeout while waiting for PMIC_STATUS_OK==1 when switching to PMIC.\n0: disables timeout.  Do not change this register after setting PWR_PMIC_CTL.PMIC_CONFIGURED.\n>0: enables timeout of PMIC_STATUS_TIMEOUT*128us (nominal, clocked by IMO).  Timeout expiration triggers reset."]
    #[inline(always)]
    pub fn pmic_status_timeout(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, PwrPmicCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,PwrPmicCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable PMIC.  This bit will not set if PMIC_CONFIGURED==0.  Use PWR_PMIC_STATUS.ENABLED to know the actual status of PMIC.  It will differ from this bit in the following cases:\nA) Do not enter DEEPSLEEP while the sequencer is busy (see PWR_PMIC_STATUS.PMIC_SEQ_BUSY).  The hardware sequencer disables PMIC during DEEPSLEEP entry and enables it upon wakeup.\nB) The debugger requests the chip remain powered up.  Hardware prevents PMIC from disabling when this bit is cleared.  Hardware does not automatically enable PMIC in response to debugger power up request.  If this bit is low when the debugger deasserts the power up request, the hardware sequencer will disable PMIC."]
    #[inline(always)]
    pub fn pmic_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrPmicCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrPmicCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrPmicCtl2 {
    #[inline(always)]
    fn default() -> PwrPmicCtl2 {
        <crate::RegValueT<PwrPmicCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrPmicCtl4_SPEC;
impl crate::sealed::RegSpec for PwrPmicCtl4_SPEC {
    type DataType = u32;
}

#[doc = "PMIC Control Register 4"]
pub type PwrPmicCtl4 = crate::RegValueT<PwrPmicCtl4_SPEC>;

impl PwrPmicCtl4 {
    #[doc = "Disables the VADJ circuitry.  This can be used to decrease current consumption if the entire feedback network is outside the device.\n0: Device generates VADJ when PMIC is enabled.  This allows the feedback loop to compensate for voltage drops in the PCB and package.\n1: Device does not generate VADJ, and it must not be part of the PMIC feedback loop.  This reduces current by turning off the internal resistor divider that generates VADJ."]
    #[inline(always)]
    pub fn pmic_vadj_dis(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrPmicCtl4_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrPmicCtl4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Configures PMIC behavior during DEEPSLEEP.\n0: Device operates from internal regulators during DEEPSLEEP.  If PMIC is enabled at the beginning of the DEEPSLEEP transition, hardware changes to the internal regulators and disables the PMIC.\n1: DEEPSLEEP transition does not change PMIC enable."]
    #[inline(always)]
    pub fn pmic_dpslp(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrPmicCtl4_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrPmicCtl4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrPmicCtl4 {
    #[inline(always)]
    fn default() -> PwrPmicCtl4 {
        <crate::RegValueT<PwrPmicCtl4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkPathSelect_SPEC;
impl crate::sealed::RegSpec for ClkPathSelect_SPEC {
    type DataType = u32;
}

#[doc = "Clock Path Select Register"]
pub type ClkPathSelect = crate::RegValueT<ClkPathSelect_SPEC>;

impl ClkPathSelect {
    #[doc = "Selects a source for clock PATH<i>.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.  It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time."]
    #[inline(always)]
    pub fn path_mux(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7,
        1,
        0,
        clk_path_select::PathMux,
        clk_path_select::PathMux,
        ClkPathSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7,
            1,
            0,
            clk_path_select::PathMux,
            clk_path_select::PathMux,
            ClkPathSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClkPathSelect {
    #[inline(always)]
    fn default() -> ClkPathSelect {
        <crate::RegValueT<ClkPathSelect_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_path_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PathMux_SPEC;
    pub type PathMux = crate::EnumBitfieldStruct<u8, PathMux_SPEC>;
    impl PathMux {
        #[doc = "IMO - Internal R/C Oscillator"]
        pub const IMO: Self = Self::new(0);

        #[doc = "EXTCLK - External Clock Pin"]
        pub const EXTCLK: Self = Self::new(1);

        #[doc = "ECO - External-Crystal Oscillator"]
        pub const ECO: Self = Self::new(2);

        #[doc = "ALTHF - Alternate High-Frequency clock input (product-specific clock)"]
        pub const ALTHF: Self = Self::new(3);

        #[doc = "DSI_MUX - Output of DSI mux for this path.  Using a DSI source directly as root of HFCLK will result in undefined behavior."]
        pub const DSI_MUX: Self = Self::new(4);

        #[doc = "LPECO - Low-Power External-Crystal Oscillator"]
        pub const LPECO: Self = Self::new(5);

        #[doc = "IHO - Internal High-speed Oscillator"]
        pub const IHO: Self = Self::new(6);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkRootSelect_SPEC;
impl crate::sealed::RegSpec for ClkRootSelect_SPEC {
    type DataType = u32;
}

#[doc = "Clock Root Select Register"]
pub type ClkRootSelect = crate::RegValueT<ClkRootSelect_SPEC>;

impl ClkRootSelect {
    #[doc = "Selects a clock path for HFCLK<k> and SRSS DSI input <k>.  The output of this mux goes to the direct mux (see CLK_DIRECT_SELECT).  Use CLK_SELECT_PATH\\[i\\] to configure the desired path.  The number of clock paths is product-specific, and selecting an unimplemented path is not supported.  Some paths may have FLL or PLL available (product-specific), and the control and bypass mux selections of these are in other registers.  Configure the FLL using CLK_FLL_CONFIG register.  Configure a PLL using the related CLK_PLL_CONFIG\\[k\\] register.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.  It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time."]
    #[inline(always)]
    pub fn root_mux(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        clk_root_select::RootMux,
        clk_root_select::RootMux,
        ClkRootSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            clk_root_select::RootMux,
            clk_root_select::RootMux,
            ClkRootSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Obsolete.  Do not use in new designs."]
    #[inline(always)]
    pub fn root_div(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, ClkRootSelect_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,ClkRootSelect_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects predivider value for this clock root and DSI input.  This divider is after DIRECT_MUX.  For products with DSI, the output of this mux is routed to DSI for use as a signal.  For products with clock supervision, the output of this mux is the monitored clock for CSV_HF<k>."]
    #[inline(always)]
    pub fn root_div_int(
        self,
    ) -> crate::common::RegisterField<
        8,
        0xf,
        1,
        0,
        clk_root_select::RootDivInt,
        clk_root_select::RootDivInt,
        ClkRootSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0xf,
            1,
            0,
            clk_root_select::RootDivInt,
            clk_root_select::RootDivInt,
            ClkRootSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Enable for this clock root.  All clock roots default to disabled (ENABLE==0) except HFCLK0, which cannot be disabled."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkRootSelect_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkRootSelect_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkRootSelect {
    #[inline(always)]
    fn default() -> ClkRootSelect {
        <crate::RegValueT<ClkRootSelect_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_root_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct RootMux_SPEC;
    pub type RootMux = crate::EnumBitfieldStruct<u8, RootMux_SPEC>;
    impl RootMux {
        #[doc = "Select PATH0"]
        pub const PATH_0: Self = Self::new(0);

        #[doc = "Select PATH1"]
        pub const PATH_1: Self = Self::new(1);

        #[doc = "Select PATH2"]
        pub const PATH_2: Self = Self::new(2);

        #[doc = "Select PATH3"]
        pub const PATH_3: Self = Self::new(3);

        #[doc = "Select PATH4"]
        pub const PATH_4: Self = Self::new(4);

        #[doc = "Select PATH5"]
        pub const PATH_5: Self = Self::new(5);

        #[doc = "Select PATH6"]
        pub const PATH_6: Self = Self::new(6);

        #[doc = "Select PATH7"]
        pub const PATH_7: Self = Self::new(7);

        #[doc = "Select PATH8"]
        pub const PATH_8: Self = Self::new(8);

        #[doc = "Select PATH9"]
        pub const PATH_9: Self = Self::new(9);

        #[doc = "Select PATH10"]
        pub const PATH_10: Self = Self::new(10);

        #[doc = "Select PATH11"]
        pub const PATH_11: Self = Self::new(11);

        #[doc = "Select PATH12"]
        pub const PATH_12: Self = Self::new(12);

        #[doc = "Select PATH13"]
        pub const PATH_13: Self = Self::new(13);

        #[doc = "Select PATH14"]
        pub const PATH_14: Self = Self::new(14);

        #[doc = "Select PATH15"]
        pub const PATH_15: Self = Self::new(15);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct RootDivInt_SPEC;
    pub type RootDivInt = crate::EnumBitfieldStruct<u8, RootDivInt_SPEC>;
    impl RootDivInt {
        #[doc = "Transparent mode, feed through selected clock source w/o dividing."]
        pub const NO_DIV: Self = Self::new(0);

        #[doc = "Divide selected clock source by 2"]
        pub const DIV_BY_2: Self = Self::new(1);

        #[doc = "Divide selected clock source by 3"]
        pub const DIV_BY_3: Self = Self::new(2);

        #[doc = "Divide selected clock source by 4"]
        pub const DIV_BY_4: Self = Self::new(3);

        #[doc = "Divide selected clock source by 5"]
        pub const DIV_BY_5: Self = Self::new(4);

        #[doc = "Divide selected clock source by 6"]
        pub const DIV_BY_6: Self = Self::new(5);

        #[doc = "Divide selected clock source by 7"]
        pub const DIV_BY_7: Self = Self::new(6);

        #[doc = "Divide selected clock source by 8"]
        pub const DIV_BY_8: Self = Self::new(7);

        #[doc = "Divide selected clock source by 9"]
        pub const DIV_BY_9: Self = Self::new(8);

        #[doc = "Divide selected clock source by 10"]
        pub const DIV_BY_10: Self = Self::new(9);

        #[doc = "Divide selected clock source by 11"]
        pub const DIV_BY_11: Self = Self::new(10);

        #[doc = "Divide selected clock source by 12"]
        pub const DIV_BY_12: Self = Self::new(11);

        #[doc = "Divide selected clock source by 13"]
        pub const DIV_BY_13: Self = Self::new(12);

        #[doc = "Divide selected clock source by 14"]
        pub const DIV_BY_14: Self = Self::new(13);

        #[doc = "Divide selected clock source by 15"]
        pub const DIV_BY_15: Self = Self::new(14);

        #[doc = "Divide selected clock source by 16"]
        pub const DIV_BY_16: Self = Self::new(15);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkDirectSelect_SPEC;
impl crate::sealed::RegSpec for ClkDirectSelect_SPEC {
    type DataType = u32;
}

#[doc = "Clock Root Direct Select Register"]
pub type ClkDirectSelect = crate::RegValueT<ClkDirectSelect_SPEC>;

impl ClkDirectSelect {
    #[doc = "Direct selection mux that allows IMO to bypass most of the clock mux structure.    For products with multiple regulators, this mux can be used to reduce current without requiring significant reconfiguration of the clocking network.  The default value of HFCLK<0>==ROOT_MUX, and the default value for other clock trees is product-specific."]
    #[inline(always)]
    pub fn direct_mux(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x1,
        1,
        0,
        clk_direct_select::DirectMux,
        clk_direct_select::DirectMux,
        ClkDirectSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x1,
            1,
            0,
            clk_direct_select::DirectMux,
            clk_direct_select::DirectMux,
            ClkDirectSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClkDirectSelect {
    #[inline(always)]
    fn default() -> ClkDirectSelect {
        <crate::RegValueT<ClkDirectSelect_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_direct_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct DirectMux_SPEC;
    pub type DirectMux = crate::EnumBitfieldStruct<u8, DirectMux_SPEC>;
    impl DirectMux {
        #[doc = "Select IMO"]
        pub const IMO: Self = Self::new(0);

        #[doc = "Select ROOT_MUX selection"]
        pub const ROOT_MUX: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkSelect_SPEC;
impl crate::sealed::RegSpec for ClkSelect_SPEC {
    type DataType = u32;
}

#[doc = "Clock selection register"]
pub type ClkSelect = crate::RegValueT<ClkSelect_SPEC>;

impl ClkSelect {
    #[doc = "Select source for LFCLK.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.  Writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.  It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time."]
    #[inline(always)]
    pub fn lfclk_sel(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7,
        1,
        0,
        clk_select::LfclkSel,
        clk_select::LfclkSel,
        ClkSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7,
            1,
            0,
            clk_select::LfclkSel,
            clk_select::LfclkSel,
            ClkSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Selects clock PATH<k>, where k=PUMP_SEL.  The output of this mux goes to the PUMP_DIV to make PUMPCLK  Each product has a specific number of available clock paths.  Selecting a path that is not implemented on a product will result in undefined behavior.  Note that this is not a glitch free mux."]
    #[inline(always)]
    pub fn pump_sel(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, ClkSelect_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,ClkSelect_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Division ratio for PUMPCLK.  Uses selected PUMP_SEL clock as the source."]
    #[inline(always)]
    pub fn pump_div(
        self,
    ) -> crate::common::RegisterField<
        12,
        0x7,
        1,
        0,
        clk_select::PumpDiv,
        clk_select::PumpDiv,
        ClkSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0x7,
            1,
            0,
            clk_select::PumpDiv,
            clk_select::PumpDiv,
            ClkSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Enable the pump clock.  PUMP_ENABLE and the PUMP_SEL mux are not glitch-free to minimize side-effects, avoid changing the PUMP_SEL and PUMP_DIV while changing PUMP_ENABLE.  To change the settings, do the following:\n1) If the pump clock is enabled, write PUMP_ENABLE=0 without changing PUMP_SEL and PUMP_DIV.\n2) Change PUMP_SEL and PUMP_DIV to desired settings with PUMP_ENABLE=0.\n3) Write PUMP_ENABLE=1 without changing PUMP_SEL and PUMP_DIV."]
    #[inline(always)]
    pub fn pump_enable(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, ClkSelect_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,ClkSelect_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkSelect {
    #[inline(always)]
    fn default() -> ClkSelect {
        <crate::RegValueT<ClkSelect_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct LfclkSel_SPEC;
    pub type LfclkSel = crate::EnumBitfieldStruct<u8, LfclkSel_SPEC>;
    impl LfclkSel {
        #[doc = "ILO - Internal Low-speed Oscillator"]
        pub const ILO: Self = Self::new(0);

        #[doc = "WCO - Watch-Crystal Oscillator.  Requires Backup domain to be present and properly configured (including external watch crystal, if used)."]
        pub const WCO: Self = Self::new(1);

        #[doc = "ALTLF - Alternate Low-Frequency Clock.  Capability is product-specific"]
        pub const ALTLF: Self = Self::new(2);

        #[doc = "PILO - Precision ILO, if present."]
        pub const PILO: Self = Self::new(3);

        #[doc = "ILO1 - Internal Low-speed Oscillator #1, if present."]
        pub const ILO_1: Self = Self::new(4);

        #[doc = "ECO_PRESCALER - External-Crystal Oscillator after prescaling, if present.  Does not work in DEEPSLEEP or HIBERNATE modes.  Intended for applications that operate in ACTIVE/SLEEP modes only.  This option is only valid when ECO is present in the product. Not compatible with an clk_sys frequency <48MHz."]
        pub const ECO_PRESCALER: Self = Self::new(5);

        #[doc = "LPECO_PRESCALER - Low-Power External-Crystal Oscillator after prescaling, if present.  This choice works in ACTIVE/SLEEP/DEEPSLEEP modes.  This option is only valid when LPECO is present in the product."]
        pub const LPECO_PRESCALER: Self = Self::new(6);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PumpDiv_SPEC;
    pub type PumpDiv = crate::EnumBitfieldStruct<u8, PumpDiv_SPEC>;
    impl PumpDiv {
        #[doc = "Transparent mode, feed through selected clock source w/o dividing."]
        pub const NO_DIV: Self = Self::new(0);

        #[doc = "Divide selected clock source by 2"]
        pub const DIV_BY_2: Self = Self::new(1);

        #[doc = "Divide selected clock source by 4"]
        pub const DIV_BY_4: Self = Self::new(2);

        #[doc = "Divide selected clock source by 8"]
        pub const DIV_BY_8: Self = Self::new(3);

        #[doc = "Divide selected clock source by 16"]
        pub const DIV_BY_16: Self = Self::new(4);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkIlo0Config_SPEC;
impl crate::sealed::RegSpec for ClkIlo0Config_SPEC {
    type DataType = u32;
}

#[doc = "ILO0 Configuration"]
pub type ClkIlo0Config = crate::RegValueT<ClkIlo0Config_SPEC>;

impl ClkIlo0Config {
    #[doc = "This register indicates that ILO0 should stay enabled during XRES and HIBERNATE modes.  If backup voltage domain is implemented on the product, this bit also indicates if ILO0 should stay enabled through power-related resets on other supplies, e.g.. BOD on VDDD/VCCD.  Writes to this field are ignored unless the WDT is unlocked.  This register is reset when the backup logic resets.\n0: ILO0 turns off during XRES, HIBERNATE, and power-related resets.  ILO0 configuration and trims are reset by these events.\n1: ILO0 stays enabled, as described above.  ILO0 configuration and trims are not reset by these events."]
    #[inline(always)]
    pub fn ilo0_backup(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkIlo0Config_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ClkIlo0Config_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ilo0_mon_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkIlo0Config_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ClkIlo0Config_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for ILO.  Writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\n\nHT-variant: This register will not clear unless PWR_CTL2.BGREF_LPMODE==0. After enabling, the first ILO0 cycle occurs within 12us and is +/-10 percent accuracy.  Thereafter, ILO0 is +/-5 percent accurate."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkIlo0Config_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkIlo0Config_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkIlo0Config {
    #[inline(always)]
    fn default() -> ClkIlo0Config {
        <crate::RegValueT<ClkIlo0Config_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkIlo1Config_SPEC;
impl crate::sealed::RegSpec for ClkIlo1Config_SPEC {
    type DataType = u32;
}

#[doc = "ILO1 Configuration"]
pub type ClkIlo1Config = crate::RegValueT<ClkIlo1Config_SPEC>;

impl ClkIlo1Config {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn ilo1_mon_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkIlo1Config_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ClkIlo1Config_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for ILO1.\n\nHT-variant: After enabling, the first ILO1 cycle occurs within 12us and is +/-10 percent accuracy.  Thereafter, ILO1 is +/-5 percent accurate."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkIlo1Config_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkIlo1Config_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkIlo1Config {
    #[inline(always)]
    fn default() -> ClkIlo1Config {
        <crate::RegValueT<ClkIlo1Config_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkImoConfig_SPEC;
impl crate::sealed::RegSpec for ClkImoConfig_SPEC {
    type DataType = u32;
}

#[doc = "IMO Configuration"]
pub type ClkImoConfig = crate::RegValueT<ClkImoConfig_SPEC>;

impl ClkImoConfig {
    #[doc = "Enable for IMO during DEEPSLEEP.  This bit configures IMO behavior during DEEPSLEEP:\n0: IMO is automatically disabled during DEEPSLEEP and enables upon wakeup;\n1: IMO is kept enabled throughout DEEPSLEEP"]
    #[inline(always)]
    pub fn dpslp_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkImoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ClkImoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for IMO oscillator.  This bit must be high at all times for all functions to work properly.  Hardware will automatically disable the IMO during HIBERNATE and XRES.  It will automatically disable during DEEPSLEEP if DPSLP_ENABLE==0."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkImoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkImoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkImoConfig {
    #[inline(always)]
    fn default() -> ClkImoConfig {
        <crate::RegValueT<ClkImoConfig_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkEcoConfig_SPEC;
impl crate::sealed::RegSpec for ClkEcoConfig_SPEC {
    type DataType = u32;
}

#[doc = "ECO Configuration Register"]
pub type ClkEcoConfig = crate::RegValueT<ClkEcoConfig_SPEC>;

impl ClkEcoConfig {
    #[doc = "Automatic Gain Control (AGC) enable.  When set, the oscillation amplitude is controlled to the level selected by CLK_ECO_CONFIG2.ATRIM.  When low, the amplitude is not explicitly controlled and can be as high as the vddd supply.  WARNING: use care when disabling AGC because driving a crystal beyond its rated limit can permanently damage the crystal."]
    #[inline(always)]
    pub fn agc_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ClkEcoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ClkEcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECO prescaler disable command (mutually exclusive with ECO_DIV_ENABLE). SW sets this field to \'1\' and HW sets this field to \'0\'.\n\nHW sets ECO_DIV_DISABLE field to \'0\' immediately and HW sets CLK_ECO_PRESCALE.ECO_DIV_EN field to \'0\' immediately."]
    #[inline(always)]
    pub fn eco_div_disable(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, ClkEcoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,ClkEcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECO prescaler enable command (mutually exclusive with ECO_DIV_DISABLE). ECO Prescaler only works in ACTIVE and SLEEP modes.  SW sets this field to \'1\' to enable the divider and HW sets this field to \'0\' to indicate that divider enabling has completed. When the divider is enabled, its integer and fractional counters are initialized to \'0\'. If a divider is to be re-enabled using different integer and fractional divider values, the SW should follow these steps:\n0: Disable the divider using the ECO_DIV_DISABLE field.\n1: Configure CLK_ECO_PRESCALE registers.\n2: Enable the divider using the ECO_DIV_ENABLE field.\n\nHW sets the ECO_DIV_ENABLE field to \'0\' when the enabling is performed and HW set CLK_ECO_PRESCALER.ENABLED to \'1\' when the enabling is performed."]
    #[inline(always)]
    pub fn eco_div_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ClkEcoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,ClkEcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for ECO oscillator.  Configure the settings in CLK_ECO_CONFIG2 to work with the selected crystal, before enabling ECO."]
    #[inline(always)]
    pub fn eco_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkEcoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkEcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkEcoConfig {
    #[inline(always)]
    fn default() -> ClkEcoConfig {
        <crate::RegValueT<ClkEcoConfig_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkEcoPrescale_SPEC;
impl crate::sealed::RegSpec for ClkEcoPrescale_SPEC {
    type DataType = u32;
}

#[doc = "ECO Prescaler Configuration Register"]
pub type ClkEcoPrescale = crate::RegValueT<ClkEcoPrescale_SPEC>;

impl ClkEcoPrescale {
    #[doc = "ECO prescaler enabled. HW sets this field to \'1\' as a result of an CLK_ECO_CONFIG.ECO_DIV_ENABLE command. HW sets this field to \'0\' as a result on a CLK_ECO_CONFIG.ECO_DIV_DISABLE command.  ECO prescaler is incompatible with DEEPSLEEP modes, and firmware must disable it before entering DEEPSLEEP."]
    #[inline(always)]
    pub fn eco_div_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkEcoPrescale_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,ClkEcoPrescale_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "8-bit fractional value, sufficient to get prescaler output within the +/-65ppm calibration range.  Do not change this setting when ECO Prescaler is enabled."]
    #[inline(always)]
    pub fn eco_frac_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, ClkEcoPrescale_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,ClkEcoPrescale_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "10-bit integer value allows for ECO frequencies up to 33.55MHz.  Subtract one from the desired divide value when writing this field.  For example, to divide by 1, write ECO_INT_DIV=0.  Do not change this setting when ECO Prescaler is enabled."]
    #[inline(always)]
    pub fn eco_int_div(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x3ff,
        1,
        0,
        u16,
        u16,
        ClkEcoPrescale_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x3ff,
            1,
            0,
            u16,
            u16,
            ClkEcoPrescale_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClkEcoPrescale {
    #[inline(always)]
    fn default() -> ClkEcoPrescale {
        <crate::RegValueT<ClkEcoPrescale_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkEcoStatus_SPEC;
impl crate::sealed::RegSpec for ClkEcoStatus_SPEC {
    type DataType = u32;
}

#[doc = "ECO Status Register"]
pub type ClkEcoStatus = crate::RegValueT<ClkEcoStatus_SPEC>;

impl ClkEcoStatus {
    #[doc = "Indicates the ECO internal oscillator circuit has sufficient amplitude.  It may not meet the PPM accuracy or duty cycle spec."]
    #[inline(always)]
    pub fn eco_ok(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkEcoStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,ClkEcoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the ECO internal oscillator circuit has had enough time to fully stabilize.  This is the output of a counter since ECO was enabled, and it does not check the ECO output.  It is recommended to also confirm ECO_OK==1."]
    #[inline(always)]
    pub fn eco_ready(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ClkEcoStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,ClkEcoStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkEcoStatus {
    #[inline(always)]
    fn default() -> ClkEcoStatus {
        <crate::RegValueT<ClkEcoStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkPiloConfig_SPEC;
impl crate::sealed::RegSpec for ClkPiloConfig_SPEC {
    type DataType = u32;
}

#[doc = "Precision ILO Configuration Register"]
pub type ClkPiloConfig = crate::RegValueT<ClkPiloConfig_SPEC>;

impl ClkPiloConfig {
    #[doc = "If backup domain is present on this product, this register indicates that PILO should stay enabled for use by backup domain during XRES, and HIBERNATE mode.    If backup voltage domain is implemented on the product, PILO should stay enabled through power-related resets on other supplies, e.g.. BOD on VDDD/VCCD.   If the PILO is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\n0: PILO turns off at XRES/BOD events.  (unless backup voltage domain is implemented on the product)\n1: PILO remains on if backup domain is present and powered even for XRES/BOD or HIBERNATE entry."]
    #[inline(always)]
    pub fn pilo_backup(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkPiloConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ClkPiloConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "PILO second order temperature curvature correction enable.  If the PILO is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\n0: Disable second order temperature curvature correction.\n1: Enable second order temperature curvature correction."]
    #[inline(always)]
    pub fn pilo_tcsc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ClkPiloConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,ClkPiloConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable PILO.  If the PILO is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register."]
    #[inline(always)]
    pub fn pilo_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkPiloConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkPiloConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkPiloConfig {
    #[inline(always)]
    fn default() -> ClkPiloConfig {
        <crate::RegValueT<ClkPiloConfig_SPEC> as RegisterValue<_>>::new(65536)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkFllConfig_SPEC;
impl crate::sealed::RegSpec for ClkFllConfig_SPEC {
    type DataType = u32;
}

#[doc = "FLL Configuration Register"]
pub type ClkFllConfig = crate::RegValueT<ClkFllConfig_SPEC>;

impl ClkFllConfig {
    #[doc = "Multiplier to determine CCO frequency in multiples of the frequency of the selected reference clock (Fref).\n\nFfll = (FLL_MULT)  * (Fref / REFERENCE_DIV) / (OUTPUT_DIV+1)"]
    #[inline(always)]
    pub fn fll_mult(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        ClkFllConfig_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            ClkFllConfig_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Control bits for Output divider.  Set the divide value before enabling the FLL, and do not change it while FLL is enabled.\n0: no division\n1: divide by 2"]
    #[inline(always)]
    pub fn fll_output_div(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ClkFllConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,ClkFllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for FLL.  The FLL requires firmware sequencing when enabling and disabling.  Hardware handles sequencing automatically when entering/exiting DEEPSLEEP.\n\nTo enable the FLL, use the following sequence:\n1) Configure FLL and CCO settings.  Do not modify CLK_FLL_CONFIG3.BYPASS_SEL (must be AUTO) or CLK_FLL_CONFIG.FLL_ENABLE (must be 0).\n2) Enable the CCO by writing CLK_FLL_CONFIG4.CCO_ENABLE=1\n3) Wait until CLK_FLL_STATUS.CCO_READY==1.\n4) Ensure the reference clock has stabilized.\n5) Write FLL_ENABLE=1.\n6) Optionally wait until CLK_FLL_STATUS.LOCKED==1.  The hardware automatically changes to the FLL output when LOCKED==1.\n\nTo disable the FLL, use the following sequence:\n1) Write CLK_FLL_CONFIG3.BYPASS_SEL=FLL_REF.\n2) Read CLK_FLL_CONFIG3.BYPASS_SEL to ensure the write completes (read is not optional).\n3) Wait at least ten cycles of either FLL reference clock or FLL output clock, whichever is slower.\n4) Disable FLL with FLL_ENABLE=0.\n5) Disable the CCO by writing CLK_FLL_CONFIG4.CCO_ENABLE=0.\n6) Write CLK_FLL_CONFIG3.BYPASS_SEL=AUTO.\n7) Read CLK_FLL_CONFIG3.BYPASS_SEL to ensure the write completes (read is not optional).\n8) Wait three cycles of FLL reference clock.\n\n0: Block is powered off\n1: Block is powered on"]
    #[inline(always)]
    pub fn fll_enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkFllConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkFllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkFllConfig {
    #[inline(always)]
    fn default() -> ClkFllConfig {
        <crate::RegValueT<ClkFllConfig_SPEC> as RegisterValue<_>>::new(16777216)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkFllConfig2_SPEC;
impl crate::sealed::RegSpec for ClkFllConfig2_SPEC {
    type DataType = u32;
}

#[doc = "FLL Configuration Register 2"]
pub type ClkFllConfig2 = crate::RegValueT<ClkFllConfig2_SPEC>;

impl ClkFllConfig2 {
    #[doc = "Control bits for reference divider.  Set the divide value before enabling the FLL, and do not change it while FLL is enabled.\n0: illegal (undefined behavior)\n1: divide by 1\n...\n8191: divide by 8191"]
    #[inline(always)]
    pub fn fll_ref_div(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1fff,
        1,
        0,
        u16,
        u16,
        ClkFllConfig2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1fff,
            1,
            0,
            u16,
            u16,
            ClkFllConfig2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Lock tolerance sets the error threshold for when the FLL output is considered locked to the reference input.  A high tolerance can be used to lock more quickly or allow less accuracy.  The tolerance is the allowed difference between the count value for the ideal formula and the measured value.\n0: tolerate error of 1 count value\n1: tolerate error of 2 count values\n...\n255: tolerate error of 256 count values"]
    #[inline(always)]
    pub fn lock_tol(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, ClkFllConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,ClkFllConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Update tolerance sets the error threshold for when the FLL will update the CCO frequency settings.  The update tolerance is the allowed difference between the count value for the ideal formula and the measured value. UPDATE_TOL should be less than LOCK_TOL."]
    #[inline(always)]
    pub fn update_tol(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, ClkFllConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,ClkFllConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkFllConfig2 {
    #[inline(always)]
    fn default() -> ClkFllConfig2 {
        <crate::RegValueT<ClkFllConfig2_SPEC> as RegisterValue<_>>::new(131073)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkFllConfig3_SPEC;
impl crate::sealed::RegSpec for ClkFllConfig3_SPEC {
    type DataType = u32;
}

#[doc = "FLL Configuration Register 3"]
pub type ClkFllConfig3 = crate::RegValueT<ClkFllConfig3_SPEC>;

impl ClkFllConfig3 {
    #[doc = "FLL Loop Filter Gain Setting #1.  The proportional gain is the sum of FLL_LF_IGAIN and FLL_LF_PGAIN.\n0: 1/256\n1: 1/128\n2: 1/64\n3: 1/32\n4: 1/16\n5: 1/8\n6: 1/4\n7: 1/2\n8: 1.0\n9: 2.0\n10: 4.0\n11: 8.0\n>=12: illegal"]
    #[inline(always)]
    pub fn fll_lf_igain(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, ClkFllConfig3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,ClkFllConfig3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FLL Loop Filter Gain Setting #2.  The proportional gain is the sum of FLL_LF_IGAIN and FLL_LF_PGAIN.\n0: 1/256\n1: 1/128\n2: 1/64\n3: 1/32\n4: 1/16\n5: 1/8\n6: 1/4\n7: 1/2\n8: 1.0\n9: 2.0\n10: 4.0\n11: 8.0\n>=12: illegal"]
    #[inline(always)]
    pub fn fll_lf_pgain(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, ClkFllConfig3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,ClkFllConfig3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of undivided reference clock cycles to wait after changing the CCO trim until the loop measurement restarts.  A delay allows the CCO output to settle and gives a more accurate measurement.  The default is tuned to an 8MHz reference clock since the IMO is expected to be the most common use case.\n0: no settling time\n1: wait one reference clock cycle\n...\n8191: wait 8191 reference clock cycles"]
    #[inline(always)]
    pub fn settling_count(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x1fff,
        1,
        0,
        u16,
        u16,
        ClkFllConfig3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x1fff,
            1,
            0,
            u16,
            u16,
            ClkFllConfig3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Bypass mux located just after FLL output.  This register can be written while the FLL is enabled.  When changing BYPASS_SEL, do not turn off the reference clock or CCO clock for five cycles (whichever is slower).  Whenever BYPASS_SEL is changed, it is required to read CLK_FLL_CONFIG3 to ensure the change takes effect."]
    #[inline(always)]
    pub fn bypass_sel(
        self,
    ) -> crate::common::RegisterField<
        28,
        0x3,
        1,
        0,
        clk_fll_config3::BypassSel,
        clk_fll_config3::BypassSel,
        ClkFllConfig3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            28,
            0x3,
            1,
            0,
            clk_fll_config3::BypassSel,
            clk_fll_config3::BypassSel,
            ClkFllConfig3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClkFllConfig3 {
    #[inline(always)]
    fn default() -> ClkFllConfig3 {
        <crate::RegValueT<ClkFllConfig3_SPEC> as RegisterValue<_>>::new(10240)
    }
}
pub mod clk_fll_config3 {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct BypassSel_SPEC;
    pub type BypassSel = crate::EnumBitfieldStruct<u8, BypassSel_SPEC>;
    impl BypassSel {
        #[doc = "Automatic using lock indicator.  When unlocked, automatically selects FLL reference input (bypass mode).  When locked, automatically selects FLL output.  This can allow some processing to occur while the FLL is locking, such as after DEEPSLEEP wakeup.  It is incompatible with clock supervision, because the frequency changes based on the lock signal."]
        pub const AUTO: Self = Self::new(0);

        #[doc = "Similar to AUTO, except the clock is gated off when unlocked.  This is compatible with clock supervision, because the supervisors allow no clock during startup (until a timeout occurs), and the clock targets the proper frequency whenever it is running."]
        pub const LOCKED_OR_NOTHING: Self = Self::new(1);

        #[doc = "Select FLL reference input (bypass mode).  Ignores lock indicator"]
        pub const FLL_REF: Self = Self::new(2);

        #[doc = "Select FLL output.  Ignores lock indicator."]
        pub const FLL_OUT: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkFllConfig4_SPEC;
impl crate::sealed::RegSpec for ClkFllConfig4_SPEC {
    type DataType = u32;
}

#[doc = "FLL Configuration Register 4"]
pub type ClkFllConfig4 = crate::RegValueT<ClkFllConfig4_SPEC>;

impl ClkFllConfig4 {
    #[doc = "Maximum CCO offset allowed (used to prevent FLL dynamics from selecting an CCO frequency that the logic cannot support)"]
    #[inline(always)]
    pub fn cco_limit(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, ClkFllConfig4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,ClkFllConfig4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Frequency range of CCO"]
    #[inline(always)]
    pub fn cco_range(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x7,
        1,
        0,
        clk_fll_config4::CcoRange,
        clk_fll_config4::CcoRange,
        ClkFllConfig4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x7,
            1,
            0,
            clk_fll_config4::CcoRange,
            clk_fll_config4::CcoRange,
            ClkFllConfig4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "CCO frequency code.  This is updated by HW when the FLL is enabled.  It can be manually updated to use the CCO in an open loop configuration.  The meaning of each frequency code depends on the range."]
    #[inline(always)]
    pub fn cco_freq(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x1ff,
        1,
        0,
        u16,
        u16,
        ClkFllConfig4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x1ff,
            1,
            0,
            u16,
            u16,
            ClkFllConfig4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Disable CCO frequency update by FLL hardware\n0: Hardware update of CCO settings is allowed.  Use this setting for normal FLL operation.\n1: Hardware update of CCO settings is disabled.  Use this setting for open-loop FLL operation."]
    #[inline(always)]
    pub fn cco_hw_update_dis(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkFllConfig4_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ClkFllConfig4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable the CCO.  It is required to enable the CCO before using the FLL.\n0: Block is powered off\n1: Block is powered on"]
    #[inline(always)]
    pub fn cco_enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkFllConfig4_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkFllConfig4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkFllConfig4 {
    #[inline(always)]
    fn default() -> ClkFllConfig4 {
        <crate::RegValueT<ClkFllConfig4_SPEC> as RegisterValue<_>>::new(255)
    }
}
pub mod clk_fll_config4 {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct CcoRange_SPEC;
    pub type CcoRange = crate::EnumBitfieldStruct<u8, CcoRange_SPEC>;
    impl CcoRange {
        #[doc = "Target frequency is in range \\[48, 64) MHz"]
        pub const RANGE_0: Self = Self::new(0);

        #[doc = "Target frequency is in range \\[64, 85) MHz"]
        pub const RANGE_1: Self = Self::new(1);

        #[doc = "Target frequency is in range \\[85, 113) MHz"]
        pub const RANGE_2: Self = Self::new(2);

        #[doc = "Target frequency is in range \\[113, 150) MHz"]
        pub const RANGE_3: Self = Self::new(3);

        #[doc = "Target frequency is in range \\[150, 200\\] MHz"]
        pub const RANGE_4: Self = Self::new(4);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkFllStatus_SPEC;
impl crate::sealed::RegSpec for ClkFllStatus_SPEC {
    type DataType = u32;
}

#[doc = "FLL Status Register"]
pub type ClkFllStatus = crate::RegValueT<ClkFllStatus_SPEC>;

impl ClkFllStatus {
    #[doc = "FLL Lock Indicator"]
    #[inline(always)]
    pub fn locked(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkFllStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,ClkFllStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This bit sets whenever the FLL is enabled and goes out of lock.  This bit stays set until cleared by firmware.\nNote: When exiting Deep Sleep with FLL enabled, UNLOCK_OCCURRED will set. Therefore, after FLL successfully locks, FW should clear UNLOCK_OCCURRED flag to prevent a false positive that would indicate that FLL erroneously unlocked."]
    #[inline(always)]
    pub fn unlock_occurred(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ClkFllStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ClkFllStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This indicates that the CCO is internally settled and ready to use."]
    #[inline(always)]
    pub fn cco_ready(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, ClkFllStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,ClkFllStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkFllStatus {
    #[inline(always)]
    fn default() -> ClkFllStatus {
        <crate::RegValueT<ClkFllStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkEcoConfig2_SPEC;
impl crate::sealed::RegSpec for ClkEcoConfig2_SPEC {
    type DataType = u32;
}

#[doc = "ECO Configuration Register 2"]
pub type ClkEcoConfig2 = crate::RegValueT<ClkEcoConfig2_SPEC>;

impl ClkEcoConfig2 {
    #[doc = "Watch Dog Trim -  Delta voltage below steady state level\n0x0 - 50mV\n0x1 - 75mV\n0x2 - 100mV\n0x3 - 125mV\n0x4 - 150mV\n0x5 - 175mV\n0x6 - 200mV\n0x7 - 225mV"]
    #[inline(always)]
    pub fn wdtrim(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, ClkEcoConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,ClkEcoConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Amplitude trim to set the crystal drive level when ECO_CONFIG.AGC_EN=1.  WARNING: use care when setting this field because driving a crystal beyond its rated limit can permanently damage the crystal.\n0x0 - 150mV\n0x1 - 175mV\n0x2 - 200mV\n0x3 - 225mV\n0x4 - 250mV\n0x5 - 275mV\n0x6 - 300mV\n0x7 - 325mV\n0x8 - 350mV\n0x9 - 375mV\n0xA - 400mV\n0xB - 425mV\n0xC - 450mV\n0xD - 475mV\n0xE - 500mV\n0xF - 525mV"]
    #[inline(always)]
    pub fn atrim(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, ClkEcoConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,ClkEcoConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter Trim - 3rd harmonic oscillation"]
    #[inline(always)]
    pub fn ftrim(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, ClkEcoConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,ClkEcoConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Feedback resistor Trim"]
    #[inline(always)]
    pub fn rtrim(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, ClkEcoConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<10,0x3,1,0,u8,u8,ClkEcoConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Gain Trim - Startup time."]
    #[inline(always)]
    pub fn gtrim(
        self,
    ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, ClkEcoConfig2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<12,0x7,1,0,u8,u8,ClkEcoConfig2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkEcoConfig2 {
    #[inline(always)]
    fn default() -> ClkEcoConfig2 {
        <crate::RegValueT<ClkEcoConfig2_SPEC> as RegisterValue<_>>::new(3)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkIloConfig_SPEC;
impl crate::sealed::RegSpec for ClkIloConfig_SPEC {
    type DataType = u32;
}

#[doc = "ILO Configuration"]
pub type ClkIloConfig = crate::RegValueT<ClkIloConfig_SPEC>;

impl ClkIloConfig {
    #[doc = "If backup domain is present on this product, this register indicates that ILO should stay enabled for use by backup domain during XRES, HIBERNATE mode, and through power-related resets like BOD on VDDD/VCCD.  Writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\n0: ILO turns off at XRES/BOD event or HIBERNATE entry.\n1: ILO remains on if backup domain is present and powered even for XRES/BOD or HIBERNATE entry."]
    #[inline(always)]
    pub fn ilo_backup(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkIloConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ClkIloConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Master enable for ILO.  Writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.  After enabling, it takes at most two cycles to reach the accuracy spec."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkIloConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkIloConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkIloConfig {
    #[inline(always)]
    fn default() -> ClkIloConfig {
        <crate::RegValueT<ClkIloConfig_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkTrimIloCtl_SPEC;
impl crate::sealed::RegSpec for ClkTrimIloCtl_SPEC {
    type DataType = u32;
}

#[doc = "ILO Trim Register"]
pub type ClkTrimIloCtl = crate::RegValueT<ClkTrimIloCtl_SPEC>;

impl ClkTrimIloCtl {
    #[doc = "IL0 frequency trims.  LSB step size is 1.5 percent (typical) of the frequency."]
    #[inline(always)]
    pub fn ilo_ftrim(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, ClkTrimIloCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,ClkTrimIloCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkTrimIloCtl {
    #[inline(always)]
    fn default() -> ClkTrimIloCtl {
        <crate::RegValueT<ClkTrimIloCtl_SPEC> as RegisterValue<_>>::new(44)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkTrimIlo0Ctl_SPEC;
impl crate::sealed::RegSpec for ClkTrimIlo0Ctl_SPEC {
    type DataType = u32;
}

#[doc = "ILO0 Trim Register"]
pub type ClkTrimIlo0Ctl = crate::RegValueT<ClkTrimIlo0Ctl_SPEC>;

impl ClkTrimIlo0Ctl {
    #[doc = "ILO0 frequency trims.  LSB step size is 1.5 percent (typical) of the frequency."]
    #[inline(always)]
    pub fn ilo0_ftrim(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, ClkTrimIlo0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,ClkTrimIlo0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ILO0 internal monitor trim."]
    #[inline(always)]
    pub fn ilo0_montrim(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, ClkTrimIlo0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,ClkTrimIlo0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkTrimIlo0Ctl {
    #[inline(always)]
    fn default() -> ClkTrimIlo0Ctl {
        <crate::RegValueT<ClkTrimIlo0Ctl_SPEC> as RegisterValue<_>>::new(1324)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkMfSelect_SPEC;
impl crate::sealed::RegSpec for ClkMfSelect_SPEC {
    type DataType = u32;
}

#[doc = "Medium Frequency Clock Select Register"]
pub type ClkMfSelect = crate::RegValueT<ClkMfSelect_SPEC>;

impl ClkMfSelect {
    #[doc = "Select source for MFCLK (clk_mf).  Note that not all products support all clock sources.  Selecting a clock source that is not supported results in undefined behavior."]
    #[inline(always)]
    pub fn mfclk_sel(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7,
        1,
        0,
        clk_mf_select::MfclkSel,
        clk_mf_select::MfclkSel,
        ClkMfSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7,
            1,
            0,
            clk_mf_select::MfclkSel,
            clk_mf_select::MfclkSel,
            ClkMfSelect_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Divide selected clock source by (1+MFCLK_DIV).  The output of this divider is MFCLK (clk_mf).  Allows for integer divisions in the range \\[1, 256\\].  Do not change this setting while ENABLE==1."]
    #[inline(always)]
    pub fn mfclk_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, ClkMfSelect_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,ClkMfSelect_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for MFCLK (clk_mf).  When disabling clk_mf, do not disable the source until after 5 clk_mf periods.  clk_mf continues to operate in DEEPSLEEP for compatible sources.  Firmware must disable clk_mf before entering DEEPSLEEP if the source is not compatible with DEEPSLEEP mode."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkMfSelect_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkMfSelect_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkMfSelect {
    #[inline(always)]
    fn default() -> ClkMfSelect {
        <crate::RegValueT<ClkMfSelect_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod clk_mf_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct MfclkSel_SPEC;
    pub type MfclkSel = crate::EnumBitfieldStruct<u8, MfclkSel_SPEC>;
    impl MfclkSel {
        #[doc = "MFO - Medium Frequency Oscillator.  DEEPSLEEP compatibility is product-specific.  See CLK_MFO_CONFIG for capability of this product."]
        pub const MFO: Self = Self::new(0);

        #[doc = "ILO - Internal Low-speed Oscillator."]
        pub const ILO: Self = Self::new(1);

        #[doc = "WCO - Watch-Crystal Oscillator, if present."]
        pub const WCO: Self = Self::new(2);

        #[doc = "ALTLF - Alternate Low-Frequency Clock.  Capability is product-specific"]
        pub const ALTLF: Self = Self::new(3);

        #[doc = "PILO - Precision ILO, if present."]
        pub const PILO: Self = Self::new(4);

        #[doc = "ILO1 - Internal Low-speed Oscillator #1, if present."]
        pub const ILO_1: Self = Self::new(5);

        #[doc = "ECO_PRESCALER - External-Crystal Oscillator, if present, after prescaling in CLK_ECO_PRESCALE.  Intended for applications that operate in ACTIVE/SLEEP modes only.  Does not work in DEEPSLEEP mode."]
        pub const ECO_PRESCALER: Self = Self::new(6);

        #[doc = "LPECO - Low Power External Crystal Oscillator, if present."]
        pub const LPECO: Self = Self::new(7);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkMfoConfig_SPEC;
impl crate::sealed::RegSpec for ClkMfoConfig_SPEC {
    type DataType = u32;
}

#[doc = "MFO Configuration Register"]
pub type ClkMfoConfig = crate::RegValueT<ClkMfoConfig_SPEC>;

impl ClkMfoConfig {
    #[doc = "Enable for MFO during DEEPSLEEP.  This bit is ignored when ENABLE==0.  When ENABLE==1:\n0: MFO is automatically disabled during DEEPSLEEP and enables upon wakeup;\n1: MFO is kept enabled throughout DEEPSLEEP"]
    #[inline(always)]
    pub fn dpslp_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkMfoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ClkMfoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for Medium Frequency Oscillator (MFO) to generate clk_mf.  It is product-specific whether this is a separate component or implemented as a divided version of another clock (eg. IMO)."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkMfoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkMfoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkMfoConfig {
    #[inline(always)]
    fn default() -> ClkMfoConfig {
        <crate::RegValueT<ClkMfoConfig_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkIhoConfig_SPEC;
impl crate::sealed::RegSpec for ClkIhoConfig_SPEC {
    type DataType = u32;
}

#[doc = "IHO Configuration Register"]
pub type ClkIhoConfig = crate::RegValueT<ClkIhoConfig_SPEC>;

impl ClkIhoConfig {
    #[doc = "Enable for Internal High-speed Oscillator (IHO) to generate clk_iho."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkIhoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkIhoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkIhoConfig {
    #[inline(always)]
    fn default() -> ClkIhoConfig {
        <crate::RegValueT<ClkIhoConfig_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkAlthfCtl_SPEC;
impl crate::sealed::RegSpec for ClkAlthfCtl_SPEC {
    type DataType = u32;
}

#[doc = "Alternate High Frequency Clock Control Register"]
pub type ClkAlthfCtl = crate::RegValueT<ClkAlthfCtl_SPEC>;

impl ClkAlthfCtl {
    #[doc = "Indicates that ALTHF is actually enabled.  The delay between a transition on ALTHF_ENABLE and ALTHF_ENABLED is product specific."]
    #[inline(always)]
    pub fn althf_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkAlthfCtl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,ClkAlthfCtl_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Enable for ALTHF clock when used by SRSS.  There may be independent control of ALTHF by another subsystem, and this bit prevents ALTHF from being disabled when SRSS needs it.  SRSS automatically removes its enable request during DEEPSLEEP and lower modes."]
    #[inline(always)]
    pub fn althf_enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkAlthfCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkAlthfCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkAlthfCtl {
    #[inline(always)]
    fn default() -> ClkAlthfCtl {
        <crate::RegValueT<ClkAlthfCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkPllConfig_SPEC;
impl crate::sealed::RegSpec for ClkPllConfig_SPEC {
    type DataType = u32;
}

#[doc = "PLL Configuration Register"]
pub type ClkPllConfig = crate::RegValueT<ClkPllConfig_SPEC>;

impl ClkPllConfig {
    #[doc = "Control bits for feedback divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0-21: illegal (undefined behavior)\n22: divide by 22\n...\n112: divide by 112\n>112: illegal (undefined behavior)"]
    #[inline(always)]
    pub fn feedback_div(
        self,
    ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, ClkPllConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7f,1,0,u8,u8,ClkPllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Control bits for reference divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0: illegal (undefined behavior)\n1: divide by 1\n...\n20: divide by 20\nothers: illegal (undefined behavior)"]
    #[inline(always)]
    pub fn reference_div(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, ClkPllConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,ClkPllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Control bits for Output divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0: illegal (undefined behavior)\n1: illegal (undefined behavior)\n2: divide by 2.  Suitable for direct usage as HFCLK source.\n...\n16: divide by 16.  Suitable for direct usage as HFCLK source.\n>16: illegal (undefined behavior)"]
    #[inline(always)]
    pub fn output_div(
        self,
    ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, ClkPllConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x1f,1,0,u8,u8,ClkPllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lock_delay(
        self,
    ) -> crate::common::RegisterField<25, 0x3, 1, 0, u8, u8, ClkPllConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<25,0x3,1,0,u8,u8,ClkPllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "VCO frequency range selection.  Configure this bit according to the targeted VCO frequency.  Do not change this setting while the PLL is enabled.\n0: VCO frequency is \\[200MHz, 400MHz\\]\n1: VCO frequency is \\[170MHz, 200MHz)"]
    #[inline(always)]
    pub fn pll_lf_mode(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, ClkPllConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,ClkPllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Bypass mux located just after PLL output.  This selection is glitch-free and can be changed while the PLL is running.  When changing BYPASS_SEL, do not turn off the reference clock or PLL clock for five cycles (whichever is slower)."]
    #[inline(always)]
    pub fn bypass_sel(
        self,
    ) -> crate::common::RegisterField<
        28,
        0x3,
        1,
        0,
        clk_pll_config::BypassSel,
        clk_pll_config::BypassSel,
        ClkPllConfig_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            28,
            0x3,
            1,
            0,
            clk_pll_config::BypassSel,
            clk_pll_config::BypassSel,
            ClkPllConfig_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Master enable for PLL.  Setup FEEDBACK_DIV, REFERENCE_DIV, and OUTPUT_DIV at least one cycle before setting ENABLE=1.\n\nFpll = (FEEDBACK_DIV)  * (Fref / REFERENCE_DIV) / (OUTPUT_DIV)\n\n0: Block is disabled.  When the PLL disables, hardware controls the bypass mux as described in BYPASS_SEL, before disabling the PLL circuit.\n1: Block is enabled"]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ClkPllConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,ClkPllConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkPllConfig {
    #[inline(always)]
    fn default() -> ClkPllConfig {
        <crate::RegValueT<ClkPllConfig_SPEC> as RegisterValue<_>>::new(131350)
    }
}
pub mod clk_pll_config {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct BypassSel_SPEC;
    pub type BypassSel = crate::EnumBitfieldStruct<u8, BypassSel_SPEC>;
    impl BypassSel {
        #[doc = "Automatic using lock indicator.  When unlocked, automatically selects PLL reference input (bypass mode).  When locked, automatically selects PLL output.  If ENABLE=0, automatically selects PLL reference input."]
        pub const AUTO: Self = Self::new(0);

        #[doc = "Similar to AUTO, except the clock is gated off when unlocked.  This is compatible with clock supervision, because the supervisors allow no clock during startup (until a timeout occurs), and the clock targets the proper frequency whenever it is running.  If ENABLE=0, no clock is output."]
        pub const LOCKED_OR_NOTHING: Self = Self::new(1);

        #[doc = "Select PLL reference input (bypass mode).  Ignores lock indicator"]
        pub const PLL_REF: Self = Self::new(2);

        #[doc = "Select PLL output.  Ignores lock indicator.  If ENABLE=0, no clock is output."]
        pub const PLL_OUT: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkPllStatus_SPEC;
impl crate::sealed::RegSpec for ClkPllStatus_SPEC {
    type DataType = u32;
}

#[doc = "PLL Status Register"]
pub type ClkPllStatus = crate::RegValueT<ClkPllStatus_SPEC>;

impl ClkPllStatus {
    #[doc = "PLL Lock Indicator"]
    #[inline(always)]
    pub fn locked(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkPllStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,ClkPllStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This bit sets whenever the PLL Lock bit goes low, and stays set until cleared by firmware."]
    #[inline(always)]
    pub fn unlock_occurred(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ClkPllStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ClkPllStatus_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkPllStatus {
    #[inline(always)]
    fn default() -> ClkPllStatus {
        <crate::RegValueT<ClkPllStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CsvRefSel_SPEC;
impl crate::sealed::RegSpec for CsvRefSel_SPEC {
    type DataType = u32;
}

#[doc = "Select CSV Reference clock for Active domain"]
pub type CsvRefSel = crate::RegValueT<CsvRefSel_SPEC>;

impl CsvRefSel {
    #[doc = "Selects a source for clock clk_ref_hf.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.   It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time."]
    #[inline(always)]
    pub fn ref_mux(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7,
        1,
        0,
        csv_ref_sel::RefMux,
        csv_ref_sel::RefMux,
        CsvRefSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7,
            1,
            0,
            csv_ref_sel::RefMux,
            csv_ref_sel::RefMux,
            CsvRefSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CsvRefSel {
    #[inline(always)]
    fn default() -> CsvRefSel {
        <crate::RegValueT<CsvRefSel_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod csv_ref_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct RefMux_SPEC;
    pub type RefMux = crate::EnumBitfieldStruct<u8, RefMux_SPEC>;
    impl RefMux {
        #[doc = "IMO - Internal R/C Oscillator"]
        pub const IMO: Self = Self::new(0);

        #[doc = "EXTCLK - External Clock Pin"]
        pub const EXTCLK: Self = Self::new(1);

        #[doc = "ECO - External-Crystal Oscillator"]
        pub const ECO: Self = Self::new(2);

        #[doc = "ALTHF - Alternate High-Frequency clock input (product-specific clock)"]
        pub const ALTHF: Self = Self::new(3);

        #[doc = "IHO - Internal High-speed Oscillator"]
        pub const IHO: Self = Self::new(4);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ResCause_SPEC;
impl crate::sealed::RegSpec for ResCause_SPEC {
    type DataType = u32;
}

#[doc = "Reset Cause Observation Register"]
pub type ResCause = crate::RegValueT<ResCause_SPEC>;

impl ResCause {
    #[doc = "A basic WatchDog Timer (WDT) reset has occurred since last power cycle.  ULP products: This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above).\n\nFor products that support high-voltage cause detection, this bit blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_wdt(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn reset_act_fault(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn reset_dpslp_fault(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Test controller or debugger asserted reset. Only resets debug domain.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_tc_dbgreset(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "A CPU requested a system reset through it\'s SYSRESETREQ.  This can be done via a debugger probe or in firmware.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_soft(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #0.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above). This bit is only valid when parameter NUM_MCWDT>0"]
    #[inline(always)]
    pub fn reset_mcwdt0(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #1.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above). This bit is only valid when parameter NUM_MCWDT>1"]
    #[inline(always)]
    pub fn reset_mcwdt1(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #2.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above). This bit is only valid when parameter NUM_MCWDT>2"]
    #[inline(always)]
    pub fn reset_mcwdt2(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #3.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above). This bit is only valid when parameter NUM_MCWDT>3"]
    #[inline(always)]
    pub fn reset_mcwdt3(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for ResCause {
    #[inline(always)]
    fn default() -> ResCause {
        <crate::RegValueT<ResCause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ResCause2_SPEC;
impl crate::sealed::RegSpec for ResCause2_SPEC {
    type DataType = u32;
}

#[doc = "Reset Cause Observation Register 2"]
pub type ResCause2 = crate::RegValueT<ResCause2_SPEC>;

impl ResCause2 {
    #[doc = "Clock supervision logic requested a reset due to loss or frequency violation of a high-frequency clock.  Each bit index K corresponds to a HFCLK<K>.  Unimplemented clock bits return zero.  Each bit is only valid when the corresponding bit in parameter MASK_HFCSV is 1 and CSV_PRESENT is set."]
    #[inline(always)]
    pub fn reset_csv_hf(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, ResCause2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,ResCause2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Clock supervision logic requested a reset due to loss or frequency violation of the reference clock source that is used to monitor the other HF clock sources.  This bit is only valid when parameter CSV_PRESENT is set."]
    #[inline(always)]
    pub fn reset_csv_ref(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ResCause2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,ResCause2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ResCause2 {
    #[inline(always)]
    fn default() -> ResCause2 {
        <crate::RegValueT<ResCause2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ResCauseExtend_SPEC;
impl crate::sealed::RegSpec for ResCauseExtend_SPEC {
    type DataType = u32;
}

#[doc = "Extended Reset Cause Observation Register"]
pub type ResCauseExtend = crate::RegValueT<ResCauseExtend_SPEC>;

impl ResCauseExtend {
    #[doc = "External XRES pin was asserted.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_xres(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "External VDDD supply crossed brown-out limit.  Note that this cause will only be observable as long as the VDDD supply does not go below the POR (power on reset) detection limit.  Below this limit it is not possible to reliably retain information in the device.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_bodvddd(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "External VDDA supply crossed the brown-out limit.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_bodvdda(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Internal VCCD core supply crossed the brown-out limit.  Note that this detector will detect gross issues with the internal core supply, but may not catch all brown-out conditions.  Functional and timing supervision (CSV, WDT) is provided to create fully failsafe internal crash detection.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_bodvccd(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overvoltage detection on the external VDDD supply.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ovdvddd(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overvoltage detection on the external VDDA supply.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ovdvdda(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overvoltage detection on the internal core VCCD supply.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ovdvccd(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overcurrent detection on the internal VCCD supply when supplied by the ACTIVE power mode linear regulator.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ocd_act_linreg(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overcurrent detection on the internal VCCD supply when supplied by the DEEPSLEEP power mode linear regulator.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ocd_dpslp_linreg(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overcurrent detection from REGHC (if present).  If REGHC is not present, hardware will never set this bit.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ocd_reghc(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "PMIC status triggered a reset.  If PMIC control is not present, hardware will never set this bit.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_pmic(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "PXRES triggered.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_pxres(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Structural reset was asserted.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_struct_xres(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Indicator that a POR occurred.  This is a high-voltage cause bit, and hardware clears the other bits when this one is set.  It does not block further recording of other high-voltage causes."]
    #[inline(always)]
    pub fn reset_porvddd(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ResCauseExtend {
    #[inline(always)]
    fn default() -> ResCauseExtend {
        <crate::RegValueT<ResCauseExtend_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ResPxresCtl_SPEC;
impl crate::sealed::RegSpec for ResPxresCtl_SPEC {
    type DataType = u32;
}

#[doc = "Programmable XRES Control Register"]
pub type ResPxresCtl = crate::RegValueT<ResPxresCtl_SPEC>;

impl ResPxresCtl {
    #[doc = "Triggers PXRES.  This causes a full-scope reset and reboot."]
    #[inline(always)]
    pub fn pxres_trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ResPxresCtl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<0,1,0,ResPxresCtl_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for ResPxresCtl {
    #[inline(always)]
    fn default() -> ResPxresCtl {
        <crate::RegValueT<ResPxresCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrCbuckCtl_SPEC;
impl crate::sealed::RegSpec for PwrCbuckCtl_SPEC {
    type DataType = u32;
}

#[doc = "Core Buck Control Register"]
pub type PwrCbuckCtl = crate::RegValueT<PwrCbuckCtl_SPEC>;

impl PwrCbuckCtl {
    #[doc = "Voltage output selection.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.   The actual CBUCK voltage is the maximum of this setting, the settings for all enabled step-down regulators (see PWR_SDR*_CTL), and the minimum DEEPSLEEP setting (which is not user configurable).  These settings follow the formula (0.76+0.02*CBUCK_VSEL).\n0: 0.76V, 1: 0.78V, 2: 0.80V, 3: 0.82V, 4: 0.84V, 5: 0.86V, 6: 0.88V, 7: 0.90V, 8: 0.92V, 9: 0.94V, 10: 0.96V, 11: 0.98V, 12: 1.00V, 13: 1.02V, 14: 1.04V, 15: 1.06V, 16: 1.08V, 17: 1.10V, 18: 1.12V, 19: 1.14V, 20: 1.16V, 21: 1.18V, 22: 1.20V, 23: 1.22V, 24: 1.24V, 25: 1.26V, 26: 1.28V, 27: 1.30V, 28: 1.32V, 29: 1.34V, 30: 1.36V, 31: 1.38V."]
    #[inline(always)]
    pub fn cbuck_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrCbuckCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrCbuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "CBUCK mode.  Low ripple (high power) modes are intended for analog that needs low ripple.  Low power mode is suitable for digital processing.\nThe CBUCK mode is defined as = {mode*_sr_mode, mode*_sr_hp_submode\\[1:0\\], mode*_sr_lp_submode\\[1:0\\]}\nThe actual CBUCK mode is the maximum of this setting and the settings of all enabled step-down regulators.\n0x11: HP, PFM Auto, High-Low (default Active)\n0x01: LP, PFM Auto, High-Low (DeepSleep)\nSee s40power BROS for other settings"]
    #[inline(always)]
    pub fn cbuck_mode(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrCbuckCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,PwrCbuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrCbuckCtl {
    #[inline(always)]
    fn default() -> PwrCbuckCtl {
        <crate::RegValueT<PwrCbuckCtl_SPEC> as RegisterValue<_>>::new(4372)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrCbuckCtl2_SPEC;
impl crate::sealed::RegSpec for PwrCbuckCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Core Buck Control Register 2"]
pub type PwrCbuckCtl2 = crate::RegValueT<PwrCbuckCtl2_SPEC>;

impl PwrCbuckCtl2 {
    #[doc = "Forces the CBUCK to use the settings in PWR_CBUCK_CTL register, ignoring the other hardware requests.  This can be used as part of a firmware algorithm to change the voltage of an enabled stepdown regulator.  This bit is cleared by any reset."]
    #[inline(always)]
    pub fn cbuck_override(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, PwrCbuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,PwrCbuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Pauses new dynamic CBUCK transitions.  An already started transition will complete, but new dynamic transitions are paused.  This can be used as part of a firmware sequence to change the voltage setting of an enabled stepdown regulator."]
    #[inline(always)]
    pub fn cbuck_pause(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, PwrCbuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,PwrCbuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Copies the current CBUCK composite state to the fields in  PWR_CBUCK_CTL register (CBUCK_VSEL and CBUCK_MODE).  It is recommended to pause transitions using CBUCK_PAUSE to ensure the state does not change near the copy.  After it is copied, the CBUCK_OVERRIDE bit can be used to hold the CBUCK in the current state.  Note, reading this bit always returns 0.\n0: no change\n1: copy settings."]
    #[inline(always)]
    pub fn cbuck_copy_settings(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrCbuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrCbuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Causes the settings in  PWR_CBUCK_CTL register to be included in the CBUCK setting decision.  Can be used to override the normal hardware voltage behavior.  Regardless of this bit, the extra settings in  PWR_CBUCK_CTL register are not used during DEEPSLEEP."]
    #[inline(always)]
    pub fn cbuck_use_settings(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrCbuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrCbuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrCbuckCtl2 {
    #[inline(always)]
    fn default() -> PwrCbuckCtl2 {
        <crate::RegValueT<PwrCbuckCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrCbuckCtl3_SPEC;
impl crate::sealed::RegSpec for PwrCbuckCtl3_SPEC {
    type DataType = u32;
}

#[doc = "Core Buck Control Register 3"]
pub type PwrCbuckCtl3 = crate::RegValueT<PwrCbuckCtl3_SPEC>;

impl PwrCbuckCtl3 {
    #[doc = "CBUCK inrush limit selection.\n0: 10mA limit.\n1: 100mA limit."]
    #[inline(always)]
    pub fn cbuck_inrush_sel(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrCbuckCtl3_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrCbuckCtl3_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrCbuckCtl3 {
    #[inline(always)]
    fn default() -> PwrCbuckCtl3 {
        <crate::RegValueT<PwrCbuckCtl3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrCbuckStatus_SPEC;
impl crate::sealed::RegSpec for PwrCbuckStatus_SPEC {
    type DataType = u32;
}

#[doc = "Core Buck Status Register"]
pub type PwrCbuckStatus = crate::RegValueT<PwrCbuckStatus_SPEC>;

impl PwrCbuckStatus {
    #[doc = "Indicates the power management unit is finished with a transition.\n0: PMU busy\n1: PMU done"]
    #[inline(always)]
    pub fn pmu_done(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrCbuckStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,PwrCbuckStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrCbuckStatus {
    #[inline(always)]
    fn default() -> PwrCbuckStatus {
        <crate::RegValueT<PwrCbuckStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrSdr0Ctl_SPEC;
impl crate::sealed::RegSpec for PwrSdr0Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Step Down Regulator 0 Control Register"]
pub type PwrSdr0Ctl = crate::RegValueT<PwrSdr0Ctl_SPEC>;

impl PwrSdr0Ctl {
    #[doc = "Minimum voltage selection of CBUCK when using this SDR0 (see PWR_CBUCK_CTL for voltage table).  The voltage must be 60mV higher than the SDR output or the regulator output may bypass."]
    #[inline(always)]
    pub fn sdr0_cbuck_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrSdr0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Minimum CBUCK mode when using SDR0 (see PWR_CBUCK_CTL for mode table).\nDefault Active"]
    #[inline(always)]
    pub fn sdr0_cbuck_mode(
        self,
    ) -> crate::common::RegisterField<5, 0x1f, 1, 0, u8, u8, PwrSdr0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<5,0x1f,1,0,u8,u8,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DeepSleep voltage selection of CBUCK (see PWR_CBUCK_CTL for voltage table).  The voltage must be 60mV higher than the SDR output or the regulator output may bypass."]
    #[inline(always)]
    pub fn sdr0_cbuck_dpslp_vsel(
        self,
    ) -> crate::common::RegisterField<10, 0x1f, 1, 0, u8, u8, PwrSdr0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<10,0x1f,1,0,u8,u8,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DeepSleep CBUCK mode when using SDR0 (see PWR_CBUCK_CTL for mode table).\nDefault DeepSleep"]
    #[inline(always)]
    pub fn sdr0_cbuck_dpslp_mode(
        self,
    ) -> crate::common::RegisterField<15, 0x1f, 1, 0, u8, u8, PwrSdr0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<15,0x1f,1,0,u8,u8,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SDR0 output voltage.\n0: 0.850V, 1: 0.875V, 2: 0.900V, 3: 0.925V, 4: 0.950V, 5: 0.975V, 6: 1.000V, 7: 1.025V, 8: 1.050V, 9: 1.075V, 10: 1.100V, 11: 1.125V, 12: 1.150V, 13: 1.175V, 14: 1.200V, 15: 1.225V"]
    #[inline(always)]
    pub fn sdr0_vsel(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, PwrSdr0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SDR0 output voltage during DeepSleep.  (See SDR0_VSEL for voltage table)."]
    #[inline(always)]
    pub fn sdr0_dpslp_vsel(
        self,
    ) -> crate::common::RegisterField<26, 0xf, 1, 0, u8, u8, PwrSdr0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<26,0xf,1,0,u8,u8,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SDR0 bypass control.\n0: Force SDR0 to regulate.\n1: Allow SDR0 to bypass if the actual CBUCK voltage matches SDR0_CBUCK_VSEL."]
    #[inline(always)]
    pub fn sdr0_allow_bypass(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrSdr0Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrSdr0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrSdr0Ctl {
    #[inline(always)]
    fn default() -> PwrSdr0Ctl {
        <crate::RegValueT<PwrSdr0Ctl_SPEC> as RegisterValue<_>>::new(144743988)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrSdr1Ctl_SPEC;
impl crate::sealed::RegSpec for PwrSdr1Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Step Down Regulator 1 Control Register"]
pub type PwrSdr1Ctl = crate::RegValueT<PwrSdr1Ctl_SPEC>;

impl PwrSdr1Ctl {
    #[doc = "Minimum voltage selection of CBUCK when using this SDR1 (see PWR_CBUCK_CTL for voltage table).  The voltage must be 60mV higher than the SDR output or the regulator output may bypass."]
    #[inline(always)]
    pub fn sdr1_cbuck_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrSdr1Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrSdr1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Minimum CBUCK mode when using SDR1 (see PWR_CBUCK_CTL for mode table)."]
    #[inline(always)]
    pub fn sdr1_cbuck_mode(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrSdr1Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,PwrSdr1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SDR1 output voltage.\n0: 0.850V, 1: 0.875V, 2: 0.900V, 3: 0.925V, 4: 0.950V, 5: 0.975V, 6: 1.000V, 7: 1.025V, 8: 1.050V, 9: 1.075V, 10: 1.100V, 11: 1.125V, 12: 1.150V, 13: 1.175V, 14: 1.200V, 15: 1.225V"]
    #[inline(always)]
    pub fn sdr1_vsel(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, PwrSdr1Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,PwrSdr1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects hardware control for SDR1.\n0: SDR1_ENABLE controls SDR1.  Hardware controls are ignored.\n1: SDR1_ENABLE is ignored and a hardware signal is used instead.  Selecting this on products that don\'t have supporting hardware will disable SDR1."]
    #[inline(always)]
    pub fn sdr1_hw_sel(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrSdr1Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrSdr1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for SDR1."]
    #[inline(always)]
    pub fn sdr1_enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrSdr1Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrSdr1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrSdr1Ctl {
    #[inline(always)]
    fn default() -> PwrSdr1Ctl {
        <crate::RegValueT<PwrSdr1Ctl_SPEC> as RegisterValue<_>>::new(1074401556)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHvldo0Ctl_SPEC;
impl crate::sealed::RegSpec for PwrHvldo0Ctl_SPEC {
    type DataType = u32;
}

#[doc = "HVLDO0 Control Register"]
pub type PwrHvldo0Ctl = crate::RegValueT<PwrHvldo0Ctl_SPEC>;

impl PwrHvldo0Ctl {
    #[doc = "HVLDO0 output voltage.\n0: 1.8V, 1: 1.9V, 2: 2.0V, 3: 2.1V, 4: 2.2V, 5: 2.3V, 6: 2.4V, 7: 2.5V, 8: 2.6V, 9: 2.7V, 10: 2.8V, 11: 2.9V, 12: 3.0V, 13: 3.1V, 14: 3.2V, 15: 3.3V"]
    #[inline(always)]
    pub fn hvldo0_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, PwrHvldo0Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,PwrHvldo0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selects hardware control for HVLDO0.\n0: HVLDO0_ENABLE controls SDR1.  Hardware controls are ignored.\n1: HVLDO0_ENABLE is ignored and a hardware signal is used instead.  Selecting this on products that don\'t have supporting hardware will disable HVLDO0."]
    #[inline(always)]
    pub fn hvldo0_hw_sel(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrHvldo0Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrHvldo0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "HVLDO0 enable"]
    #[inline(always)]
    pub fn hvldo0_enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrHvldo0Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrHvldo0Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrHvldo0Ctl {
    #[inline(always)]
    fn default() -> PwrHvldo0Ctl {
        <crate::RegValueT<PwrHvldo0Ctl_SPEC> as RegisterValue<_>>::new(1073741831)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TstXresSecure_SPEC;
impl crate::sealed::RegSpec for TstXresSecure_SPEC {
    type DataType = u32;
}

#[doc = "SECURE TEST and FIRMWARE TEST Key control register"]
pub type TstXresSecure = crate::RegValueT<TstXresSecure_SPEC>;

impl TstXresSecure {
    #[doc = "Data byte to be set into either SECURE TEST or FIRMWARE TEST key.  Must not be changed in the same write that is toggling any of the *_WR bits below,"]
    #[inline(always)]
    pub fn data8(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TstXresSecure_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TstXresSecure_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Latch enables for each of the 4 bytes in the 32-bit FIRMWARE TEST key.  Must be toggled high and then low while keeping DATA8 to the correct value."]
    #[inline(always)]
    pub fn fw_wr(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, TstXresSecure_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,TstXresSecure_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Latch enables for each of the 4 bytes in the 32-bit SECURE TEST key.  Must be toggled high and then low while keeping DATA8 to the correct value."]
    #[inline(always)]
    pub fn secure_wr(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, TstXresSecure_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,TstXresSecure_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Indicates that the 32-bit FIRMWARE TEST key is observing the correct key.  Firmware key is reset by (A)XRES and STRUCT_XRES."]
    #[inline(always)]
    pub fn fw_key_ok(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, TstXresSecure_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<29,1,0,TstXresSecure_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates that the 32-bit SECURE TEST key is observing the correct key.  Secure key is not reset, but it will establish low after a deep power cycle that causes it to lose its written state."]
    #[inline(always)]
    pub fn secure_key_ok(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, TstXresSecure_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,TstXresSecure_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Disables the SECURE TEST key entry capability until next reset.   Must not be set in the same write when any of the above *_WR bits are set or toggling."]
    #[inline(always)]
    pub fn secure_disable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TstXresSecure_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,TstXresSecure_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TstXresSecure {
    #[inline(always)]
    fn default() -> TstXresSecure {
        <crate::RegValueT<TstXresSecure_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrTrimCbuckCtl_SPEC;
impl crate::sealed::RegSpec for PwrTrimCbuckCtl_SPEC {
    type DataType = u32;
}

#[doc = "CBUCK Trim Register"]
pub type PwrTrimCbuckCtl = crate::RegValueT<PwrTrimCbuckCtl_SPEC>;

impl PwrTrimCbuckCtl {
    #[doc = "The CBUCK voltage setting to use during DEEPSLEEP."]
    #[inline(always)]
    pub fn cbuck_dpslp_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrTrimCbuckCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrTrimCbuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "The CBUCK mode setting to use during DEEPSLEEP."]
    #[inline(always)]
    pub fn cbuck_dpslp_mode(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrTrimCbuckCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,PwrTrimCbuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrTrimCbuckCtl {
    #[inline(always)]
    fn default() -> PwrTrimCbuckCtl {
        <crate::RegValueT<PwrTrimCbuckCtl_SPEC> as RegisterValue<_>>::new(263)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrTrimPwrsysCtl_SPEC;
impl crate::sealed::RegSpec for PwrTrimPwrsysCtl_SPEC {
    type DataType = u32;
}

#[doc = "Power System Trim Register"]
pub type PwrTrimPwrsysCtl = crate::RegValueT<PwrTrimPwrsysCtl_SPEC>;

impl PwrTrimPwrsysCtl {
    #[doc = "Trim for the Active-Regulator.  This sets the output voltage level.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.  The nominal output voltage is vccd=850mV + ACT_REG_TRIM*12.5mV.  The actual output voltage will vary depending on conditions and load.  The following settings are explicitly shown for convenience, and other values may be calculated using the formula:\n5\'h04: 900mV (nominal)\n5\'h0C: 1000mV (nominal)\n5\'h14: 1100mV (nominal)\n5\'h1C: 1200mV (nominal)"]
    #[inline(always)]
    pub fn act_reg_trim(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrTrimPwrsysCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x1f,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Controls the tradeoff between output current and internal operating current for the Active Regulator.  The maximum output current depends on the silicon implementation, but an application may limit its maximum current to less than that.  This may allow a reduction in the internal operating current of the regulator.  The regulator internal operating current depends on the boost setting:\n2\'b00: 50uA\n2\'b01: 100uA\n2\'b10: 150uA\n2\'b11: 200uA\n\nThe allowed setting is a lookup table based on the chip-specific maximum (set in factory) and an application-specific maximum (set by customer).  The defaults are set assuming the application consumes the maximum allowed by the chip.\n50mA chip: 2\'b00 (default);\n100mA chip: 2\'b00 (default);\n150mA chip: 50..100mA app => 2\'b00, 150mA app => 2\'b01 (default);\n200mA chip: 50mA app => 2\'b00, 100..150mA app => 2\'b01,  200mA app => 2\'b10 (default);\n250mA chip: 50mA app => 2\'b00, 100..150mA app => 2\'b01,  200..250mA app => 2\'b10 (default);\n300mA chip: 50mA app => 2\'b00, 100..150mA app => 2\'b01, 200..250mA app => 2\'b10, 300mA app => 2\'b11 (default);\n\nThis register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn act_reg_boost(
        self,
    ) -> crate::common::RegisterField<30, 0x3, 1, 0, u8, u8, PwrTrimPwrsysCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            30,
            0x3,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrTrimPwrsysCtl {
    #[inline(always)]
    fn default() -> PwrTrimPwrsysCtl {
        <crate::RegValueT<PwrTrimPwrsysCtl_SPEC> as RegisterValue<_>>::new(20)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrTrimPwrsysCtl2_SPEC;
impl crate::sealed::RegSpec for PwrTrimPwrsysCtl2_SPEC {
    type DataType = u32;
}

#[doc = "Power System Trim Register 2"]
pub type PwrTrimPwrsysCtl2 = crate::RegValueT<PwrTrimPwrsysCtl2_SPEC>;

impl PwrTrimPwrsysCtl2 {
    #[doc = "Trim for the DeepSleep-Regulator applied during DEEPSLEEP mode.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: 0.825V\n1: 0.850V\n2: 0.875V\n3: 0.900V\n4: 0.925V\n5: 1.050V\n6: 1.100V\n7: 1.150V"]
    #[inline(always)]
    pub fn dpslp_reg_trim(
        self,
    ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, PwrTrimPwrsysCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            8,
            0x7,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Trim for the Retention-Regulator (if present) applied during DEEPSLEEP mode.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn ret_reg_trim(
        self,
    ) -> crate::common::RegisterField<
        12,
        0x7,
        1,
        0,
        u8,
        u8,
        PwrTrimPwrsysCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0x7,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Trim for the Nwell-Regulator (if present) applied during DEEPSLEEP mode.  Nwell trim is always forced to zero during (LP)ACTIVE/(LP)SLEEP modes.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn nwell_reg_trim(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x7,
        1,
        0,
        u8,
        u8,
        PwrTrimPwrsysCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x7,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Trim for the DeepSleep-Regulator applied during (LP)ACTIVE/(LP)SLEEP modes.  These are expected to be constant but provided as registers for risk mitigation.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn dpslp_reg_act_trim(
        self,
    ) -> crate::common::RegisterField<
        20,
        0x7,
        1,
        0,
        u8,
        u8,
        PwrTrimPwrsysCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            20,
            0x7,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Trim for the Retention-Regulator (if present) applied during (LP)ACTIVE/(LP)SLEEP modes.  These are expected to be constant but provided as registers for risk mitigation.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn ret_reg_act_trim(
        self,
    ) -> crate::common::RegisterField<
        24,
        0x7,
        1,
        0,
        u8,
        u8,
        PwrTrimPwrsysCtl2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            24,
            0x7,
            1,
            0,
            u8,
            u8,
            PwrTrimPwrsysCtl2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrTrimPwrsysCtl2 {
    #[inline(always)]
    fn default() -> PwrTrimPwrsysCtl2 {
        <crate::RegValueT<PwrTrimPwrsysCtl2_SPEC> as RegisterValue<_>>::new(50352640)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkTrimEcoCtl_SPEC;
impl crate::sealed::RegSpec for ClkTrimEcoCtl_SPEC {
    type DataType = u32;
}

#[doc = "ECO Trim Register"]
pub type ClkTrimEcoCtl = crate::RegValueT<ClkTrimEcoCtl_SPEC>;

impl ClkTrimEcoCtl {
    #[doc = "Current Trim"]
    #[inline(always)]
    pub fn itrim(
        self,
    ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, ClkTrimEcoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3f,1,0,u8,u8,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkTrimEcoCtl {
    #[inline(always)]
    fn default() -> ClkTrimEcoCtl {
        <crate::RegValueT<ClkTrimEcoCtl_SPEC> as RegisterValue<_>>::new(2031616)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkTrimIlo1Ctl_SPEC;
impl crate::sealed::RegSpec for ClkTrimIlo1Ctl_SPEC {
    type DataType = u32;
}

#[doc = "ILO1 Trim Register"]
pub type ClkTrimIlo1Ctl = crate::RegValueT<ClkTrimIlo1Ctl_SPEC>;

impl ClkTrimIlo1Ctl {
    #[doc = "ILO1 frequency trims.  LSB step size is 1.5 percent (typical) of the frequency."]
    #[inline(always)]
    pub fn ilo1_ftrim(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, ClkTrimIlo1Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,ClkTrimIlo1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ILO1 internal monitor trim."]
    #[inline(always)]
    pub fn ilo1_montrim(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, ClkTrimIlo1Ctl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,ClkTrimIlo1Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkTrimIlo1Ctl {
    #[inline(always)]
    fn default() -> ClkTrimIlo1Ctl {
        <crate::RegValueT<ClkTrimIlo1Ctl_SPEC> as RegisterValue<_>>::new(1324)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct WdtCtl_SPEC;
impl crate::sealed::RegSpec for WdtCtl_SPEC {
    type DataType = u32;
}

#[doc = "Watchdog Counter Control Register (Type A)"]
pub type WdtCtl = crate::RegValueT<WdtCtl_SPEC>;

impl WdtCtl {
    #[doc = "Enable this watchdog timer.  This field is retained during DEEPSLEEP and HIBERNATE modes."]
    #[inline(always)]
    pub fn wdt_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, WdtCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, WdtCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Select source for WDT.  Not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.  Writes to this field are ignored unless the WDT is unlock using WDT_LOCK register.  It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time."]
    #[inline(always)]
    pub fn wdt_clk_sel(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x3,
        1,
        0,
        wdt_ctl::WdtClkSel,
        wdt_ctl::WdtClkSel,
        WdtCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x3,
            1,
            0,
            wdt_ctl::WdtClkSel,
            wdt_ctl::WdtClkSel,
            WdtCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Prohibits writing to WDT_*, CLK_ILO_CONFIG, CLK_SELECT.LFCLK_SEL, and CLK_TRIM_ILO_CTL registers when not equal 0.  Requires at least two different writes to unlock.  A change in WDT_LOCK takes effect beginning with the next write cycle.\nNote that this field is 2 bits to force multiple writes only.  It represents only a single write protect signal protecting all those registers at the same time.  WDT will lock on any reset.  This field is not retained during DEEPSLEEP or HIBERNATE mode, so the WDT will be locked after wakeup from these modes."]
    #[inline(always)]
    pub fn wdt_lock(
        self,
    ) -> crate::common::RegisterField<
        30,
        0x3,
        1,
        0,
        wdt_ctl::WdtLock,
        wdt_ctl::WdtLock,
        WdtCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            30,
            0x3,
            1,
            0,
            wdt_ctl::WdtLock,
            wdt_ctl::WdtLock,
            WdtCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for WdtCtl {
    #[inline(always)]
    fn default() -> WdtCtl {
        <crate::RegValueT<WdtCtl_SPEC> as RegisterValue<_>>::new(3221225473)
    }
}
pub mod wdt_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct WdtClkSel_SPEC;
    pub type WdtClkSel = crate::EnumBitfieldStruct<u8, WdtClkSel_SPEC>;
    impl WdtClkSel {
        #[doc = "ILO - Internal Low-speed Oscillator"]
        pub const ILO: Self = Self::new(0);

        #[doc = "PILO - Precision ILO. If present, if present"]
        pub const PILO: Self = Self::new(1);

        #[doc = "BAK - Selected clk_bak source, if present.  See BACKUP_CTL.  This choice is not recommended for applications that rely upon the watchdog timer for safety or security, unless the product supports clock supervision of clk_bak (CSV_BAK).  Generation of clk_bak is not protected by WDT_LOCK and is in a different memory region with potentially different security attributes."]
        pub const BAK: Self = Self::new(2);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct WdtLock_SPEC;
    pub type WdtLock = crate::EnumBitfieldStruct<u8, WdtLock_SPEC>;
    impl WdtLock {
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
pub struct WdtCnt_SPEC;
impl crate::sealed::RegSpec for WdtCnt_SPEC {
    type DataType = u32;
}

#[doc = "Watchdog Counter Count Register (Type A)"]
pub type WdtCnt = crate::RegValueT<WdtCnt_SPEC>;

impl WdtCnt {
    #[doc = "Current value of WDT Counter.  The write feature of this register is for engineering use (DfV), have no synchronization, and can only be applied when the WDT is fully off.  When writing, the value is updated immediately in the WDT counter, but it will read back as the old value until this register resynchronizes just after the negedge of ILO.  Writes will be ignored if they occur when the WDT is enabled."]
    #[inline(always)]
    pub fn counter(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, WdtCnt_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,WdtCnt_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for WdtCnt {
    #[inline(always)]
    fn default() -> WdtCnt {
        <crate::RegValueT<WdtCnt_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct WdtMatch_SPEC;
impl crate::sealed::RegSpec for WdtMatch_SPEC {
    type DataType = u32;
}

#[doc = "Watchdog Counter Match Register (Type A)"]
pub type WdtMatch = crate::RegValueT<WdtMatch_SPEC>;

impl WdtMatch {
    #[doc = "Match value for Watchdog counter.  Every time WDT_COUNTER reaches MATCH an interrupt is generated.  Two unserviced interrupts will lead to a system reset (i.e. at the third match)."]
    #[inline(always)]
    pub fn r#match(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, WdtMatch_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            WdtMatch_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for WdtMatch {
    #[inline(always)]
    fn default() -> WdtMatch {
        <crate::RegValueT<WdtMatch_SPEC> as RegisterValue<_>>::new(4096)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct WdtMatch2_SPEC;
impl crate::sealed::RegSpec for WdtMatch2_SPEC {
    type DataType = u32;
}

#[doc = "Watchdog Counter Match Register 2 (Type A)"]
pub type WdtMatch2 = crate::RegValueT<WdtMatch2_SPEC>;

impl WdtMatch2 {
    #[doc = "The bit index to be considered the MSB for matching.  Bit indices above this setting are NOT checked against MATCH.  This value provides control over the time-to-reset of the watchdog (which happens after 3 successive matches).  The four LSBs cannot be ignored for matching.  Settings <3 behave like a setting of 3.  If the setting is higher than the number of bits in the WDT counter, all actual bits in the counter are matched."]
    #[inline(always)]
    pub fn ignore_bits_above(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, WdtMatch2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,WdtMatch2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for WdtMatch2 {
    #[inline(always)]
    fn default() -> WdtMatch2 {
        <crate::RegValueT<WdtMatch2_SPEC> as RegisterValue<_>>::new(31)
    }
}

#[doc = "Clock Supervisor (CSV) registers for Root clocks"]
#[non_exhaustive]
pub struct _CsvHf;

#[doc = "Clock Supervisor (CSV) registers for Root clocks"]
pub type CsvHf = &'static _CsvHf;

unsafe impl ::core::marker::Sync for _CsvHf {}
impl _CsvHf {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Active domain Clock Supervisor (CSV) registers"]
    #[inline(always)]
    pub fn csv(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::csv_hf::_CsvHfCsv, 7, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _CsvHf {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod csv_hf {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "Active domain Clock Supervisor (CSV) registers"]
    #[non_exhaustive]
    pub struct _CsvHfCsv;

    #[doc = "Active domain Clock Supervisor (CSV) registers"]
    pub type CsvHfCsv = &'static _CsvHfCsv;

    unsafe impl ::core::marker::Sync for _CsvHfCsv {}
    impl _CsvHfCsv {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Clock Supervision Reference Control"]
        #[inline(always)]
        pub const fn ref_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_hf_csv::RefCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_hf_csv::RefCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Clock Supervision Reference Limits"]
        #[inline(always)]
        pub const fn ref_limit(
            &self,
        ) -> &'static crate::common::Reg<csv_hf_csv::RefLimit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_hf_csv::RefLimit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Clock Supervision Monitor Control"]
        #[inline(always)]
        pub const fn mon_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_hf_csv::MonCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_hf_csv::MonCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _CsvHfCsv {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod csv_hf_csv {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefCtl_SPEC;
        impl crate::sealed::RegSpec for RefCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Control"]
        pub type RefCtl = crate::RegValueT<RefCtl_SPEC>;

        impl RefCtl {
            #[doc = "Startup delay time -1 (in reference clock cycles), after enable or DeepSleep wakeup, from reference clock start to monitored clock start.\nAt a minimum (both clocks running): STARTUP >= (PERIOD +3) * FREQ_RATIO - UPPER, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nOn top of that the actual clock startup delay and the margin for accuracy of both clocks must be added."]
            #[inline(always)]
            pub fn startup(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                RefCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RefCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies the action taken when an anomaly is detected on the monitored clock.  CSV in DeepSleep domain always do a Fault report (which also wakes up the system)."]
            #[inline(always)]
            pub fn csv_action(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x1,
                1,
                0,
                ref_ctl::CsvAction,
                ref_ctl::CsvAction,
                RefCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x1,
                    1,
                    0,
                    ref_ctl::CsvAction,
                    ref_ctl::CsvAction,
                    RefCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enables clock supervision, both frequency and loss.\nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.\nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\n\nA CSV error detection is reported to the Fault structure, or instead it can generate a power reset."]
            #[inline(always)]
            pub fn csv_en(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RefCtl {
            #[inline(always)]
            fn default() -> RefCtl {
                <crate::RegValueT<RefCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod ref_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CsvAction_SPEC;
            pub type CsvAction = crate::EnumBitfieldStruct<u8, CsvAction_SPEC>;
            impl CsvAction {
                #[doc = "Generate a fault"]
                pub const FAULT: Self = Self::new(0);

                #[doc = "Cause a power reset. This should only be used for clk_hf0."]
                pub const RESET: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefLimit_SPEC;
        impl crate::sealed::RegSpec for RefLimit_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Limits"]
        pub type RefLimit = crate::RegValueT<RefLimit_SPEC>;

        impl RefLimit {
            #[doc = "Cycle time lower limit.  Set the lower limit -1, in reference clock cycles, before the next monitored clock event is allowed to happen.  If a monitored clock event happens before this limit is reached a CSV error is detected.\nLOWER must be at least 1 less than UPPER. In case the clocks are asynchronous LOWER must be at least 3 less than UPPER."]
            #[inline(always)]
            pub fn lower(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                RefLimit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle time upper limit.  Set the upper limit -1, in reference clock cycles, before (or same time) the next monitored clock event must happen.  If a monitored clock event does not happen before this limit is reached, or does not happen at all (clock loss), a CSV error is detected."]
            #[inline(always)]
            pub fn upper(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                RefLimit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RefLimit {
            #[inline(always)]
            fn default() -> RefLimit {
                <crate::RegValueT<RefLimit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonCtl_SPEC;
        impl crate::sealed::RegSpec for MonCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Monitor Control"]
        pub type MonCtl = crate::RegValueT<MonCtl_SPEC>;

        impl MonCtl {
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens.\nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn period(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                MonCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    MonCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MonCtl {
            #[inline(always)]
            fn default() -> MonCtl {
                <crate::RegValueT<MonCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "CSV registers for the CSV Reference clock"]
#[non_exhaustive]
pub struct _CsvRef;

#[doc = "CSV registers for the CSV Reference clock"]
pub type CsvRef = &'static _CsvRef;

unsafe impl ::core::marker::Sync for _CsvRef {}
impl _CsvRef {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Active domain Clock Supervisor (CSV) registers for CSV Reference clock"]
    #[inline(always)]
    pub const fn csv(self) -> crate::srss::csv_ref::CsvRefCsv {
        unsafe {
            crate::srss::csv_ref::_CsvRefCsv::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize))
        }
    }
}

unsafe impl AsPtr for _CsvRef {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod csv_ref {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "Active domain Clock Supervisor (CSV) registers for CSV Reference clock"]
    #[non_exhaustive]
    pub struct _CsvRefCsv;

    #[doc = "Active domain Clock Supervisor (CSV) registers for CSV Reference clock"]
    pub type CsvRefCsv = &'static _CsvRefCsv;

    unsafe impl ::core::marker::Sync for _CsvRefCsv {}
    impl _CsvRefCsv {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Clock Supervision Reference Control"]
        #[inline(always)]
        pub const fn ref_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_ref_csv::RefCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_ref_csv::RefCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Clock Supervision Reference Limits"]
        #[inline(always)]
        pub const fn ref_limit(
            &self,
        ) -> &'static crate::common::Reg<csv_ref_csv::RefLimit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_ref_csv::RefLimit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Clock Supervision Monitor Control"]
        #[inline(always)]
        pub const fn mon_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_ref_csv::MonCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_ref_csv::MonCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _CsvRefCsv {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod csv_ref_csv {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefCtl_SPEC;
        impl crate::sealed::RegSpec for RefCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Control"]
        pub type RefCtl = crate::RegValueT<RefCtl_SPEC>;

        impl RefCtl {
            #[doc = "Startup delay time -1 (in reference clock cycles), after enable or DeepSleep wakeup, from reference clock start to monitored clock start.\nAt a minimum (both clocks running): STARTUP >= (PERIOD +3) * FREQ_RATIO - UPPER, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nOn top of that the actual clock startup delay and the margin for accuracy of both clocks must be added."]
            #[inline(always)]
            pub fn startup(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                RefCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RefCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies the action taken when an anomaly is detected on the monitored clock.  CSV in DeepSleep domain always do a Fault report (which also wakes up the system)."]
            #[inline(always)]
            pub fn csv_action(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x1,
                1,
                0,
                ref_ctl::CsvAction,
                ref_ctl::CsvAction,
                RefCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x1,
                    1,
                    0,
                    ref_ctl::CsvAction,
                    ref_ctl::CsvAction,
                    RefCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enables clock supervision, both frequency and loss.\nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.\nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\n\nA CSV error detection is reported to the Fault structure, or instead it can generate a power reset."]
            #[inline(always)]
            pub fn csv_en(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RefCtl {
            #[inline(always)]
            fn default() -> RefCtl {
                <crate::RegValueT<RefCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod ref_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CsvAction_SPEC;
            pub type CsvAction = crate::EnumBitfieldStruct<u8, CsvAction_SPEC>;
            impl CsvAction {
                #[doc = "Generate a fault"]
                pub const FAULT: Self = Self::new(0);

                #[doc = "Cause a power reset. This should only be used for clk_hf0."]
                pub const RESET: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefLimit_SPEC;
        impl crate::sealed::RegSpec for RefLimit_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Limits"]
        pub type RefLimit = crate::RegValueT<RefLimit_SPEC>;

        impl RefLimit {
            #[doc = "Cycle time lower limit.  Set the lower limit -1, in reference clock cycles, before the next monitored clock event is allowed to happen.  If a monitored clock event happens before this limit is reached a CSV error is detected.\nLOWER must be at least 1 less than UPPER. In case the clocks are asynchronous LOWER must be at least 3 less than UPPER."]
            #[inline(always)]
            pub fn lower(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                RefLimit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle time upper limit.  Set the upper limit -1, in reference clock cycles, before (or same time) the next monitored clock event must happen.  If a monitored clock event does not happen before this limit is reached, or does not happen at all (clock loss), a CSV error is detected."]
            #[inline(always)]
            pub fn upper(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                RefLimit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RefLimit {
            #[inline(always)]
            fn default() -> RefLimit {
                <crate::RegValueT<RefLimit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonCtl_SPEC;
        impl crate::sealed::RegSpec for MonCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Monitor Control"]
        pub type MonCtl = crate::RegValueT<MonCtl_SPEC>;

        impl MonCtl {
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens.\nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn period(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                MonCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    MonCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MonCtl {
            #[inline(always)]
            fn default() -> MonCtl {
                <crate::RegValueT<MonCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "CSV registers for LF clock"]
#[non_exhaustive]
pub struct _CsvLf;

#[doc = "CSV registers for LF clock"]
pub type CsvLf = &'static _CsvLf;

unsafe impl ::core::marker::Sync for _CsvLf {}
impl _CsvLf {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "LF clock Clock Supervisor registers"]
    #[inline(always)]
    pub const fn csv(self) -> crate::srss::csv_lf::CsvLfCsv {
        unsafe {
            crate::srss::csv_lf::_CsvLfCsv::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize))
        }
    }
}

unsafe impl AsPtr for _CsvLf {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod csv_lf {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "LF clock Clock Supervisor registers"]
    #[non_exhaustive]
    pub struct _CsvLfCsv;

    #[doc = "LF clock Clock Supervisor registers"]
    pub type CsvLfCsv = &'static _CsvLfCsv;

    unsafe impl ::core::marker::Sync for _CsvLfCsv {}
    impl _CsvLfCsv {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Clock Supervision Reference Control"]
        #[inline(always)]
        pub const fn ref_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_lf_csv::RefCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_lf_csv::RefCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Clock Supervision Reference Limits"]
        #[inline(always)]
        pub const fn ref_limit(
            &self,
        ) -> &'static crate::common::Reg<csv_lf_csv::RefLimit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_lf_csv::RefLimit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Clock Supervision Monitor Control"]
        #[inline(always)]
        pub const fn mon_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_lf_csv::MonCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_lf_csv::MonCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _CsvLfCsv {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod csv_lf_csv {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefCtl_SPEC;
        impl crate::sealed::RegSpec for RefCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Control"]
        pub type RefCtl = crate::RegValueT<RefCtl_SPEC>;

        impl RefCtl {
            #[doc = "Startup delay time -1 (in reference clock cycles), after enable, from reference clock start to monitored clock start.\nAt a minimum (both clocks running): STARTUP >= (PERIOD +3) * FREQ_RATIO - UPPER, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nOn top of that the actual clock startup delay and the margin for accuracy of both clocks must be added."]
            #[inline(always)]
            pub fn startup(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables clock supervision, both frequency and loss.\nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.\nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\nCSV in Backup domain: Clock supervision operates during Hibernate mode, can be configured to wake from Hibernate, and continues operating during reboot.\n\nA CSV error detection is reported to the Fault structure."]
            #[inline(always)]
            pub fn csv_en(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RefCtl {
            #[inline(always)]
            fn default() -> RefCtl {
                <crate::RegValueT<RefCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefLimit_SPEC;
        impl crate::sealed::RegSpec for RefLimit_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Limits"]
        pub type RefLimit = crate::RegValueT<RefLimit_SPEC>;

        impl RefLimit {
            #[doc = "Cycle time lower limit.  Set the lower limit -1, in reference clock cycles, before the next monitored clock event is allowed to happen.  If a monitored clock event happens before this limit is reached a CSV error is detected.\nLOWER must be at least 1 less than UPPER. In case the clocks are asynchronous LOWER must be at least 3 less than UPPER."]
            #[inline(always)]
            pub fn lower(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RefLimit_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle time upper limit.  Set the upper limit -1, in reference clock cycles, before (or same time) the next monitored clock event must happen.  If a monitored clock event does not happen before this limit is reached, or does not happen at all (clock loss), a CSV error is detected."]
            #[inline(always)]
            pub fn upper(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RefLimit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RefLimit {
            #[inline(always)]
            fn default() -> RefLimit {
                <crate::RegValueT<RefLimit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonCtl_SPEC;
        impl crate::sealed::RegSpec for MonCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Monitor Control"]
        pub type MonCtl = crate::RegValueT<MonCtl_SPEC>;

        impl MonCtl {
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens.\nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn period(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, MonCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,MonCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for MonCtl {
            #[inline(always)]
            fn default() -> MonCtl {
                <crate::RegValueT<MonCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "CSV registers for ILO clock"]
#[non_exhaustive]
pub struct _CsvIlo;

#[doc = "CSV registers for ILO clock"]
pub type CsvIlo = &'static _CsvIlo;

unsafe impl ::core::marker::Sync for _CsvIlo {}
impl _CsvIlo {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "HVILO clock DeepSleep domain Clock Supervisor registers"]
    #[inline(always)]
    pub const fn csv(self) -> crate::srss::csv_ilo::CsvIloCsv {
        unsafe {
            crate::srss::csv_ilo::_CsvIloCsv::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize))
        }
    }
}

unsafe impl AsPtr for _CsvIlo {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod csv_ilo {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "HVILO clock DeepSleep domain Clock Supervisor registers"]
    #[non_exhaustive]
    pub struct _CsvIloCsv;

    #[doc = "HVILO clock DeepSleep domain Clock Supervisor registers"]
    pub type CsvIloCsv = &'static _CsvIloCsv;

    unsafe impl ::core::marker::Sync for _CsvIloCsv {}
    impl _CsvIloCsv {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Clock Supervision Reference Control"]
        #[inline(always)]
        pub const fn ref_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_ilo_csv::RefCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_ilo_csv::RefCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Clock Supervision Reference Limits"]
        #[inline(always)]
        pub const fn ref_limit(
            &self,
        ) -> &'static crate::common::Reg<csv_ilo_csv::RefLimit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_ilo_csv::RefLimit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Clock Supervision Monitor Control"]
        #[inline(always)]
        pub const fn mon_ctl(
            &self,
        ) -> &'static crate::common::Reg<csv_ilo_csv::MonCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<csv_ilo_csv::MonCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _CsvIloCsv {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod csv_ilo_csv {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefCtl_SPEC;
        impl crate::sealed::RegSpec for RefCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Control"]
        pub type RefCtl = crate::RegValueT<RefCtl_SPEC>;

        impl RefCtl {
            #[doc = "Startup delay time -1 (in reference clock cycles), after enable, from reference clock start to monitored clock start.\nAt a minimum (both clocks running): STARTUP >= (PERIOD +3) * FREQ_RATIO - UPPER, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nOn top of that the actual clock startup delay and the margin for accuracy of both clocks must be added."]
            #[inline(always)]
            pub fn startup(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables clock supervision, both frequency and loss.\nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.\nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\nCSV in Backup domain: Clock supervision operates during Hibernate mode, can be configured to wake from Hibernate, and continues operating during reboot.\n\nA CSV error detection is reported to the Fault structure."]
            #[inline(always)]
            pub fn csv_en(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RefCtl {
            #[inline(always)]
            fn default() -> RefCtl {
                <crate::RegValueT<RefCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RefLimit_SPEC;
        impl crate::sealed::RegSpec for RefLimit_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Reference Limits"]
        pub type RefLimit = crate::RegValueT<RefLimit_SPEC>;

        impl RefLimit {
            #[doc = "Cycle time lower limit.  Set the lower limit -1, in reference clock cycles, before the next monitored clock event is allowed to happen.  If a monitored clock event happens before this limit is reached a CSV error is detected.\nLOWER must be at least 1 less than UPPER. In case the clocks are asynchronous LOWER must be at least 3 less than UPPER."]
            #[inline(always)]
            pub fn lower(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RefLimit_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Cycle time upper limit.  Set the upper limit -1, in reference clock cycles, before (or same time) the next monitored clock event must happen.  If a monitored clock event does not happen before this limit is reached, or does not happen at all (clock loss), a CSV error is detected."]
            #[inline(always)]
            pub fn upper(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RefLimit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RefLimit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RefLimit {
            #[inline(always)]
            fn default() -> RefLimit {
                <crate::RegValueT<RefLimit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonCtl_SPEC;
        impl crate::sealed::RegSpec for MonCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Clock Supervision Monitor Control"]
        pub type MonCtl = crate::RegValueT<MonCtl_SPEC>;

        impl MonCtl {
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens.\nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn period(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, MonCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,MonCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for MonCtl {
            #[inline(always)]
            fn default() -> MonCtl {
                <crate::RegValueT<MonCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "DPLL LP Configuration Register"]
#[non_exhaustive]
pub struct _ClkDpllLp;

#[doc = "DPLL LP Configuration Register"]
pub type ClkDpllLp = &'static _ClkDpllLp;

unsafe impl ::core::marker::Sync for _ClkDpllLp {}
impl _ClkDpllLp {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "DPLL_LP Configuration Register"]
    #[inline(always)]
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "DPLL_LP Configuration Register 2"]
    #[inline(always)]
    pub const fn config2(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "DPLL_LP Configuration Register 3"]
    #[inline(always)]
    pub const fn config3(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "DPLL_LP Configuration Register 4"]
    #[inline(always)]
    pub const fn config4(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "DPLL_LP Configuration Register 5"]
    #[inline(always)]
    pub const fn config5(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "DPLL_LP Configuration Register 6"]
    #[inline(always)]
    pub const fn config6(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "DPLL_LP Configuration Register 7"]
    #[inline(always)]
    pub const fn config7(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Config7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Config7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "DPLL_LP Status Register"]
    #[inline(always)]
    pub const fn status(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_lp::Status_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_lp::Status_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }
}

unsafe impl AsPtr for _ClkDpllLp {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod clk_dpll_lp {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "Control bits for feedback divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0-15: illegal (undefined behavior)\n16: divide by 16\n...\n125: divide by 125\n>125: illegal (undefined behavior)"]
        #[inline(always)]
        pub fn feedback_div(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Config_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Control bits for reference divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0: illegal (undefined behavior)\n1: divide by 1\n...\n16: divide by 16\nothers: illegal (undefined behavior)"]
        #[inline(always)]
        pub fn reference_div(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Config_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Control bits for Output divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0: illegal (undefined behavior)\n1: divide by 1.  Suitable for direct usage as HFCLK source.\n2: divide by 2.  Suitable for direct usage as HFCLK source.\n...\n16: divide by 16.  Suitable for direct usage as HFCLK source.\n>16: illegal (undefined behavior)"]
        #[inline(always)]
        pub fn output_div(
            self,
        ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, Config_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x1f,1,0,u8,u8,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DCO code coefficient during SAR operation; this trim bit is Fpfd frequency dependent\n0: multilply by 16, Fpfd <= 8MHZ\n1: mulitply by 28, Fpfd > 8MHz"]
        #[inline(always)]
        pub fn pll_dco_code_mult(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bypass mux located just after PLL output.  This selection is glitch-free and can be changed while the PLL is running.  When changing BYPASS_SEL, do not turn off the reference clock or PLL clock for five cycles (whichever is slower)."]
        #[inline(always)]
        pub fn bypass_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x3,
            1,
            0,
            config::BypassSel,
            config::BypassSel,
            Config_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x3,
                1,
                0,
                config::BypassSel,
                config::BypassSel,
                Config_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Master enable for PLL.  Setup FEEDBACK_DIV, REFERENCE_DIV, and OUTPUT_DIV at least one cycle before setting ENABLE=1.\n\nfOUT = (FEEDBACK_DIV + FRAC_EN*FRAC_DIV/2^24)  * (fREF / REFERENCE_DIV) / (OUTPUT_DIV)\n\n0: Block is disabled.  When the PLL disables, hardware controls the bypass mux as described in BYPASS_SEL, before disabling the PLL circuit.\n1: Block is enabled"]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config {
        #[inline(always)]
        fn default() -> Config {
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(131350)
        }
    }
    pub mod config {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct BypassSel_SPEC;
        pub type BypassSel = crate::EnumBitfieldStruct<u8, BypassSel_SPEC>;
        impl BypassSel {
            #[doc = "Automatic using lock indicator.  When unlocked, automatically selects PLL reference input (bypass mode).  When locked, automatically selects PLL output.  If ENABLE=0, automatically selects PLL reference input."]
            pub const AUTO: Self = Self::new(0);

            #[doc = "Similar to AUTO, except the clock is gated off when unlocked.  This is compatible with clock supervision, because the supervisors allow no clock during startup (until a timeout occurs), and the clock targets the proper frequency whenever it is running.  If ENABLE=0, no clock is output."]
            pub const LOCKED_OR_NOTHING: Self = Self::new(1);

            #[doc = "Select PLL reference input (bypass mode).  Ignores lock indicator"]
            pub const PLL_BYPASS: Self = Self::new(2);

            #[doc = "Select PLL output.  Ignores lock indicator.  If ENABLE=0, no clock is output."]
            pub const PLL_OUT: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config2_SPEC;
    impl crate::sealed::RegSpec for Config2_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register 2"]
    pub type Config2 = crate::RegValueT<Config2_SPEC>;

    impl Config2 {
        #[doc = "Control bits for fractional divider.  This value is interpreted as a fraction of the PFD frequency, i.e. fPFD * (FRAC_DIV/2^24).  This field can be dynamically updated within the 1000ppm control limit. It takes up to 115 AHB cycles to transfer the setting to the PLL, and writes that occur faster may be silently ignored and require the application to write again after the previous update has finished.  Reading the register returns the accepted value.  The PLL will start targeting the new value, but it may take significant time (milliseconds) to stabilize at the new average value.  Do not change the FRAC_DIV setting while the PLL is initially locking."]
        #[inline(always)]
        pub fn frac_div(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            Config2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffff,
                1,
                0,
                u32,
                u32,
                Config2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn frac_dither_en(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, Config2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables fractional division mode."]
        #[inline(always)]
        pub fn frac_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Config2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config2 {
        #[inline(always)]
        fn default() -> Config2 {
            <crate::RegValueT<Config2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config3_SPEC;
    impl crate::sealed::RegSpec for Config3_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register 3"]
    pub type Config3 = crate::RegValueT<Config3_SPEC>;

    impl Config3 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn sscg_depth(
            self,
        ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Config3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Config3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sscg_rate(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Config3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,Config3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sscg_dither_en(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Config3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,Config3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sscg_mode(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, Config3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,Config3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables spreading mode.\nWhen SSCG mode is enabled, DPLL_LP_TEST4.PLL_DIS_FAST_LOCK should be set to 1 to disable fast re-lock."]
        #[inline(always)]
        pub fn sscg_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Config3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Config3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config3 {
        #[inline(always)]
        fn default() -> Config3 {
            <crate::RegValueT<Config3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config4_SPEC;
    impl crate::sealed::RegSpec for Config4_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register 4"]
    pub type Config4 = crate::RegValueT<Config4_SPEC>;

    impl Config4 {
        #[doc = "Initial DCO code.  It is recommended to leave this at the default setting. This setting only has effect in open loop mode.  See DPLL BROS regarding test modes."]
        #[inline(always)]
        pub fn dco_code(
            self,
        ) -> crate::common::RegisterField<0, 0x7ff, 1, 0, u16, u16, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7ff,1,0,u16,u16,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn acc_mode(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tdc_mode(
            self,
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This value is a number of PFD clocks in relation to the DCO count.  Can change the number of counts, set by p_div in integer mode, by the values of -1, +1, or +2.\n0: 0\n1: -1\n2: +1\n3: +2\n\nIn integer and SSCG mode, PLL_TG must be set to 0.\nIf in fractional mode, PLL_TG must be 0 if frac_ratio <= 0.5 (pll_frac <= 2^23), PLL_TG must be 2 if frac_ratio > 0.5 (pll_frac > 2^23)."]
        #[inline(always)]
        pub fn pll_tg(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Control signal for switching to stable filter coefficients (PLL_KP_TRIM/PLL_KI_TRIM)\n0: PLL_ACC_PHASE_CNT_DONE\n1: PLL_LOCK"]
        #[inline(always)]
        pub fn acc_cnt_lock(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Config4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config4 {
        #[inline(always)]
        fn default() -> Config4 {
            <crate::RegValueT<Config4_SPEC> as RegisterValue<_>>::new(327695)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config5_SPEC;
    impl crate::sealed::RegSpec for Config5_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register 5"]
    pub type Config5 = crate::RegValueT<Config5_SPEC>;

    impl Config5 {
        #[doc = "Gain of P/I loop filter integrator path for INT operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_int(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path for INT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_int(
            self,
        ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for INT operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_acc_int(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for INT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_acc_int(
            self,
        ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config5 {
        #[inline(always)]
        fn default() -> Config5 {
            <crate::RegValueT<Config5_SPEC> as RegisterValue<_>>::new(438508580)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config6_SPEC;
    impl crate::sealed::RegSpec for Config6_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register 6"]
    pub type Config6 = crate::RegValueT<Config6_SPEC>;

    impl Config6 {
        #[doc = "Gain of P/I loop filter proportional path for FRACT operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_fract(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter proportional path for FRACT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_fract(
            self,
        ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for FRACT operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_acc_fract(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for FRACT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_acc_fract(
            self,
        ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config6 {
        #[inline(always)]
        fn default() -> Config6 {
            <crate::RegValueT<Config6_SPEC> as RegisterValue<_>>::new(438509604)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config7_SPEC;
    impl crate::sealed::RegSpec for Config7_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Configuration Register 7"]
    pub type Config7 = crate::RegValueT<Config7_SPEC>;

    impl Config7 {
        #[doc = "Gain of P/I loop filter proportional path for SSCG operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_sscg(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter proportional path for SSCG operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_sscg(
            self,
        ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for SSCG operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_acc_sscg(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for SSCG operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_acc_sscg(
            self,
        ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config7 {
        #[inline(always)]
        fn default() -> Config7 {
            <crate::RegValueT<Config7_SPEC> as RegisterValue<_>>::new(336992280)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_LP Status Register"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "PLL Lock Indicator"]
        #[inline(always)]
        pub fn locked(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit sets whenever the PLL Lock bit goes low, and stays set until cleared by firmware.\nNote: When disabling DPLL via register write, UNLOCK_OCCURRED will set. Therefore, after enabling DPLL and DPLL successfully locks, FW should clear UNLOCK_OCCURRED flag to prevent a false positive that would indicate that DPLL erroneously unlocked."]
        #[inline(always)]
        pub fn unlock_occurred(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Status_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "SRAM Trim registers"]
#[non_exhaustive]
pub struct _RamTrim;

#[doc = "SRAM Trim registers"]
pub type RamTrim = &'static _RamTrim;

unsafe impl ::core::marker::Sync for _RamTrim {}
impl _RamTrim {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Trim Register for RAM Type 0"]
    #[inline(always)]
    pub const fn trim_ram_ctl(
        &self,
    ) -> &'static crate::common::Reg<ram_trim::TrimRamCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ram_trim::TrimRamCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Trim Register for ROM"]
    #[inline(always)]
    pub const fn trim_rom_ctl(
        &self,
    ) -> &'static crate::common::Reg<ram_trim::TrimRomCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ram_trim::TrimRomCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _RamTrim {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ram_trim {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrimRamCtl_SPEC;
    impl crate::sealed::RegSpec for TrimRamCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Trim Register for RAM Type 0"]
    pub type TrimRamCtl = crate::RegValueT<TrimRamCtl_SPEC>;

    impl TrimRamCtl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrimRamCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                TrimRamCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TrimRamCtl {
        #[inline(always)]
        fn default() -> TrimRamCtl {
            <crate::RegValueT<TrimRamCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrimRomCtl_SPEC;
    impl crate::sealed::RegSpec for TrimRomCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Trim Register for ROM"]
    pub type TrimRomCtl = crate::RegValueT<TrimRomCtl_SPEC>;

    impl TrimRomCtl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrimRomCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                TrimRomCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TrimRomCtl {
        #[inline(always)]
        fn default() -> TrimRomCtl {
            <crate::RegValueT<TrimRomCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "DPLL LP Trims"]
#[non_exhaustive]
pub struct _ClkTrimDpllLp;

#[doc = "DPLL LP Trims"]
pub type ClkTrimDpllLp = &'static _ClkTrimDpllLp;

unsafe impl ::core::marker::Sync for _ClkTrimDpllLp {}
impl _ClkTrimDpllLp {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "DPLL LP Trim Register"]
    #[inline(always)]
    pub const fn dpll_lp_ctl(
        &self,
    ) -> &'static crate::common::Reg<clk_trim_dpll_lp::DpllLpCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_trim_dpll_lp::DpllLpCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "DPLL LP Trim Register 3"]
    #[inline(always)]
    pub const fn dpll_lp_ctl3(
        &self,
    ) -> &'static crate::common::Reg<clk_trim_dpll_lp::DpllLpCtl3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_trim_dpll_lp::DpllLpCtl3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "DPLL LP Trim Register 4"]
    #[inline(always)]
    pub const fn dpll_lp_ctl4(
        &self,
    ) -> &'static crate::common::Reg<clk_trim_dpll_lp::DpllLpCtl4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_trim_dpll_lp::DpllLpCtl4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "DPLL LP Test Register 4"]
    #[inline(always)]
    pub const fn dpll_lp_test4(
        &self,
    ) -> &'static crate::common::Reg<clk_trim_dpll_lp::DpllLpTest4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_trim_dpll_lp::DpllLpTest4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }
}

unsafe impl AsPtr for _ClkTrimDpllLp {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod clk_trim_dpll_lp {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DpllLpCtl_SPEC;
    impl crate::sealed::RegSpec for DpllLpCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL LP Trim Register"]
    pub type DpllLpCtl = crate::RegValueT<DpllLpCtl_SPEC>;

    impl DpllLpCtl {
        #[doc = "Successive Approximation Register (SAR) configuration.  Ignored when SAR_DIS==1.\n0x1...0xB: Number of cycles until SAR stops.\nothers: illegal\nNote: For initial lock, default should be left at 0x3. After successful lock with code write = 0, FW should set to 0x1 to improve recovery time for successive locks."]
        #[inline(always)]
        pub fn sar_cycle_stop(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Disable Successive Approximation Register during locking.\n0: Use SAR.\n1: Disable SAR."]
        #[inline(always)]
        pub fn sar_dis(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SAR FSM enable. Always set to 1 for functional mode. This register was kept in the design (and moved to hidden trim register) to increase coverage on the hard IP, and could be removed once the hard IP input is removed."]
        #[inline(always)]
        pub fn pll_sar_fsm_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trim for PLL local regulator for DCO\n0 0.906V\n1 0.786V\n2 0.846V\n3 0.876V\n4 0.936V\n5 0.966V"]
        #[inline(always)]
        pub fn ldo_dco_trim(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00\': disable, \'01\' first order SigmaDelta enabled;\'10\' third order SigmaDelta enabled;\'11\' RSVD"]
        #[inline(always)]
        pub fn pll_dco_sd_sel(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "pll ldo peripheri voltage trim (scan mode - can be \'0\' or \'1\' - not High Z)"]
        #[inline(always)]
        pub fn ldo_peri_trim(
            self,
        ) -> crate::common::RegisterField<19, 0x7, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<19,0x7,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Order of the delta-sigma modulator used for fractional mode.\nIf DPLL_LP_STRUCT_Regs.CONFIG4.ACC_MODE = 00b:\n0: 4th order\n1: 3rd order\nIf DPLL_LP_STRUCT_Regs.CONFIG4.ACC_MODE = 01b:\n0: 2nd order\n1: 1st order"]
        #[inline(always)]
        pub fn pll_frac_order(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<22,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Manual isolation control for PLL .  This field is ignored when ENABLE_CNT==1.  When controlling manually, de-assert >= 3us after ENABLE=1.  Assertion can happen in cycle just before ENABLE=0.\n0: Isolate outputs\n1: Do not isolate outputs"]
        #[inline(always)]
        pub fn isolate_n(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<23,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Terminal count for the stabilization counter handles PLL_ISOLATE_N"]
        #[inline(always)]
        pub fn isolate_cnt(
            self,
        ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3f,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable for the PLL hardware sequencer.\n0: Disables the hardware sequencer.  Before enabling the DPLL manually make sure to have DPLL_LP_STRUCT_Regs->CONFIG->BYPASS_SEL at default value to avoid unwanted glitch on clock HF root.  When disabling the PLL, first deselect it using .BYPASS_SEL=PLL_REF, wait at least six PLL clock cycles, and then disable it with .ENABLE=0.  Before entering DEEPSLEEP, firmware must switch to another clock source and disable the PLL.\n1: Enables the hardware sequencer.  The sequencer handles all PLL enable/disable transitions, including around DEEPSLEEP entry/exit."]
        #[inline(always)]
        pub fn enable_cnt(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DpllLpCtl {
        #[inline(always)]
        fn default() -> DpllLpCtl {
            <crate::RegValueT<DpllLpCtl_SPEC> as RegisterValue<_>>::new(2264924720)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DpllLpCtl3_SPEC;
    impl crate::sealed::RegSpec for DpllLpCtl3_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL LP Trim Register 3"]
    pub type DpllLpCtl3 = crate::RegValueT<DpllLpCtl3_SPEC>;

    impl DpllLpCtl3 {
        #[doc = "counter for phase accelerate cycles during PLL wakeup for INT and FRAC modes\nOptimal settings:\n4 --> 5 MHz: 127\n5-->6 MHz: 157\n6-->7 MHz: 187\n7-->8 MHz: 217\n8-->9 MHz: 255\n9-->10 MHz: 286\n10-->11 MHz: 317\n11-->12 MHz: 348\n12-->13 MHz: 379\n13-->14 MHz: 410\n14-->15 MHz: 441\n15-->16 MHz: 472\n16 MHz: \t511"]
        #[inline(always)]
        pub fn phase_acc_cnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            DpllLpCtl3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DpllLpCtl3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "counter for phase accelerate cycles during PLL wakeup SSCG mode\nOptimal settings:\n4 --> 5 MHz: 127\n5-->6 MHz: 157\n6-->7 MHz: 187\n7-->8 MHz: 217\n8-->9 MHz: 255\n9-->10 MHz: 286\n10-->11 MHz: 317\n11-->12 MHz: 348\n12-->13 MHz: 379\n13-->14 MHz: 410\n14-->15 MHz: 441\n15-->16 MHz: 472\n16 MHz: \t511"]
        #[inline(always)]
        pub fn phase_acc_cnt_sscg(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3ff,
            1,
            0,
            u16,
            u16,
            DpllLpCtl3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DpllLpCtl3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DpllLpCtl3 {
        #[inline(always)]
        fn default() -> DpllLpCtl3 {
            <crate::RegValueT<DpllLpCtl3_SPEC> as RegisterValue<_>>::new(65663)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DpllLpCtl4_SPEC;
    impl crate::sealed::RegSpec for DpllLpCtl4_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL LP Trim Register 4"]
    pub type DpllLpCtl4 = crate::RegValueT<DpllLpCtl4_SPEC>;

    impl DpllLpCtl4 {
        #[doc = "Wait time from when static phase error is within the lock window until lock signal asserts.\n0: 0 PFD clocks\n1: 2 PFD clocks\n2: 3 PFD clocks\n3: 4 PFD clocks"]
        #[inline(always)]
        pub fn lock_wait_fall(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DpllLpCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,DpllLpCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Wait time from when static phase error is within the lock window until lock signal asserts.\n0: Illegal\n1: 1 PFD clocks\n2: 2 PFD clocks\n...\n1023: 1023 PFD clocks\nOptimal settings\nf, MHz         With Code Write                    Without Code Write\n---------      ------------------------------------      ------------------------------------\n 4-->5                      6                                         33\n 5-->6                      6                                         40\n 6-->7                      6                                         49\n 7-->8                      8                                         60\n 8-->9                      8                                         85\n 9-->10                   11                                        95\n10-->11                  12                                       105\n11-->12                  14                                       115\n12-->13                  15                                       125\n13-->14                  17                                       135\n14-->15                  18                                       145\n15-->16                  20                                       155\n        16                  21                                       165\nNotes:\n1. For initial DPLL locking or when DPLL Fast Lock is disabled (PLL_DIS_FAST_LOCK=1), user must program DPLL_CTL4.LOCK_WAIT_RISE using appropriate value for \'Without Code Write\' for corresponding frequency range.\n2. After initial DPLL locking, when DPLL Fast Lock is enabled (PLL_DIS_FAST_LOCK=0), before DEEPSLEEP entry, FW must poll the DPLL_LP.STATUS.LOCKED bit to acknowledge successful DPLL lock, then must program DPLL_LP_CTL4.LOCK_WAIT_RISE using appropriate value for \'With Code Write\' for corresponding frequency range."]
        #[inline(always)]
        pub fn lock_wait_rise(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x3ff,
            1,
            0,
            u16,
            u16,
            DpllLpCtl4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DpllLpCtl4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DpllLpCtl4 {
        #[inline(always)]
        fn default() -> DpllLpCtl4 {
            <crate::RegValueT<DpllLpCtl4_SPEC> as RegisterValue<_>>::new(2640)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DpllLpTest4_SPEC;
    impl crate::sealed::RegSpec for DpllLpTest4_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL LP Test Register 4"]
    pub type DpllLpTest4 = crate::RegValueT<DpllLpTest4_SPEC>;

    impl DpllLpTest4 {
        #[doc = "FW can read the code saved by the DPLL before deepsleep.Use PLL_READ_EN to get updated DCO_CODE from the DPLL: To read properly please refer to PLL_USER_DCO_CODE_RD_EN/PLL_READ_EN.\nBefore any read, FW should check first that PLL_READ_EN is 0.\nTo account for Clock Domain Crossings, FW should wait at least 3 CLK_IMO cycles (3*125ns=375ns) between SW write and SW read operation."]
        #[inline(always)]
        pub fn pll_user_dco_code(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3fff,
            1,
            0,
            u16,
            u16,
            DpllLpTest4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3fff,
                1,
                0,
                u16,
                u16,
                DpllLpTest4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "0: Enables DPLL Fast Lock\n1: Disables DPLL Fast Lock\n\nWhen PLL_DIS_FAST_LOCK=0, if DPLL successfully locks prior to a DEEPSLEEP entry:\n- HW will read the DCO code before DEEPSLEEP entry, then write the DCO code upon DEEPSLEEP exit, to reduce DPLL lock time.\n- FW must follow the procedure described under DPLL_LP_CTL4.LOCK_WAIT_RISE Notes: 2"]
        #[inline(always)]
        pub fn pll_dis_fast_lock(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DpllLpTest4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DpllLpTest4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This bit is a self clear bit. The FW writes 1 to get an updated value in PLL_USER_DCO_CODE.HW will self clear this bit to indicate that the PLL_USER_DCO_CODE be read."]
        #[inline(always)]
        pub fn pll_read_en(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DpllLpTest4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DpllLpTest4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Reduce KI,KP coefficient during PLL deepsleep wakeup integer."]
        #[inline(always)]
        pub fn phase_acc_user_write_int(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, DpllLpTest4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0x7f,
                1,
                0,
                u8,
                u8,
                DpllLpTest4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "reduce KI,KP coefficient during PLL deepsleep wakeup fract."]
        #[inline(always)]
        pub fn phase_acc_user_write_fract(
            self,
        ) -> crate::common::RegisterField<23, 0x7f, 1, 0, u8, u8, DpllLpTest4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                23,
                0x7f,
                1,
                0,
                u8,
                u8,
                DpllLpTest4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DpllLpTest4 {
        #[inline(always)]
        fn default() -> DpllLpTest4 {
            <crate::RegValueT<DpllLpTest4_SPEC> as RegisterValue<_>>::new(135266304)
        }
    }
}

#[doc = "Multi-Counter Watchdog Timer (Type A)"]
#[non_exhaustive]
pub struct _McwdtStruct;

#[doc = "Multi-Counter Watchdog Timer (Type A)"]
pub type McwdtStruct = &'static _McwdtStruct;

unsafe impl ::core::marker::Sync for _McwdtStruct {}
impl _McwdtStruct {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Multi-Counter Watchdog Sub-counters 0/1"]
    #[inline(always)]
    pub const fn mcwdt_cntlow(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtCntlow_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtCntlow_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Sub-counter 2"]
    #[inline(always)]
    pub const fn mcwdt_cnthigh(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtCnthigh_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtCnthigh_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Match Register"]
    #[inline(always)]
    pub const fn mcwdt_match(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtMatch_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtMatch_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Configuration"]
    #[inline(always)]
    pub const fn mcwdt_config(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Control"]
    #[inline(always)]
    pub const fn mcwdt_ctl(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Register"]
    #[inline(always)]
    pub const fn mcwdt_intr(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Set Register"]
    #[inline(always)]
    pub const fn mcwdt_intr_set(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Mask Register"]
    #[inline(always)]
    pub const fn mcwdt_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Masked Register"]
    #[inline(always)]
    pub const fn mcwdt_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Lock Register"]
    #[inline(always)]
    pub const fn mcwdt_lock(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtLock_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtLock_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Multi-Counter Watchdog Counter Lower Limit Register"]
    #[inline(always)]
    pub const fn mcwdt_lower_limit(
        &self,
    ) -> &'static crate::common::Reg<mcwdt_struct::McwdtLowerLimit_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mcwdt_struct::McwdtLowerLimit_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }
}

unsafe impl AsPtr for _McwdtStruct {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod mcwdt_struct {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtCntlow_SPEC;
    impl crate::sealed::RegSpec for McwdtCntlow_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Sub-counters 0/1"]
    pub type McwdtCntlow = crate::RegValueT<McwdtCntlow_SPEC>;

    impl McwdtCntlow {
        #[doc = "Current value of sub-counter 0 for this MCWDT.  Software writes are ignored when the sub-counter is enabled."]
        #[inline(always)]
        pub fn wdt_ctr0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            McwdtCntlow_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                McwdtCntlow_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Current value of sub-counter 1 for this MCWDT.  Software writes are ignored when the sub-counter is enabled"]
        #[inline(always)]
        pub fn wdt_ctr1(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            McwdtCntlow_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                McwdtCntlow_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for McwdtCntlow {
        #[inline(always)]
        fn default() -> McwdtCntlow {
            <crate::RegValueT<McwdtCntlow_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtCnthigh_SPEC;
    impl crate::sealed::RegSpec for McwdtCnthigh_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Sub-counter 2"]
    pub type McwdtCnthigh = crate::RegValueT<McwdtCnthigh_SPEC>;

    impl McwdtCnthigh {
        #[doc = "Current value of sub-counter 2 for this MCWDT.  Software writes are ignored when the sub-counter is enabled"]
        #[inline(always)]
        pub fn wdt_ctr2(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            McwdtCnthigh_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                McwdtCnthigh_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for McwdtCnthigh {
        #[inline(always)]
        fn default() -> McwdtCnthigh {
            <crate::RegValueT<McwdtCnthigh_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtMatch_SPEC;
    impl crate::sealed::RegSpec for McwdtMatch_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Match Register"]
    pub type McwdtMatch = crate::RegValueT<McwdtMatch_SPEC>;

    impl McwdtMatch {
        #[doc = "Match value for sub-counter 0 of this MCWDT"]
        #[inline(always)]
        pub fn wdt_match0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            McwdtMatch_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                McwdtMatch_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Match value for sub-counter 1 of this MCWDT"]
        #[inline(always)]
        pub fn wdt_match1(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            McwdtMatch_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                McwdtMatch_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for McwdtMatch {
        #[inline(always)]
        fn default() -> McwdtMatch {
            <crate::RegValueT<McwdtMatch_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtConfig_SPEC;
    impl crate::sealed::RegSpec for McwdtConfig_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Configuration"]
    pub type McwdtConfig = crate::RegValueT<McwdtConfig_SPEC>;

    impl McwdtConfig {
        #[doc = "Watchdog Counter Action on Match.  Action is taken on the next increment after the values match (WDT_CTR0=WDT_MATCH0)."]
        #[inline(always)]
        pub fn wdt_mode0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            mcwdt_config::WdtMode0,
            mcwdt_config::WdtMode0,
            McwdtConfig_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                mcwdt_config::WdtMode0,
                mcwdt_config::WdtMode0,
                McwdtConfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Clear Watchdog Counter when WDT_CTR0=WDT_MATCH0. In other words WDT_CTR0 divides LFCLK by (WDT_MATCH0+1).\n0: Free running counter\n1: Clear on match.  In this mode, the minimum legal setting of WDT_MATCH0 is 1."]
        #[inline(always)]
        pub fn wdt_clear0(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Cascade Watchdog Counters 0,1.  Counter 1 increments the cycle after WDT_CTR0=WDT_MATCH0.\n0: Independent counters\n1: Cascaded counters"]
        #[inline(always)]
        pub fn wdt_cascade0_1(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Watchdog Counter Action on service before lower limit."]
        #[inline(always)]
        pub fn wdt_lower_mode0(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x3,
            1,
            0,
            mcwdt_config::WdtLowerMode0,
            mcwdt_config::WdtLowerMode0,
            McwdtConfig_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x3,
                1,
                0,
                mcwdt_config::WdtLowerMode0,
                mcwdt_config::WdtLowerMode0,
                McwdtConfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Carry out behavior that applies when WDT_CASCADE0_1==1.  This bit is not used when WDT_CASCADE0_1==0.\n0: carry out on counter 0 match.\n1: carry out on counter 0 roll-over."]
        #[inline(always)]
        pub fn wdt_carry0_1(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies matching behavior when WDT_CASCADE0_1==1.  When WDT_CASCADE0_1==0, this bit is not used and match is based on counter 1 alone.\n0: Match based on counter 1 alone.\n1: Match based on counter 1 and counter 0 matching simultaneously."]
        #[inline(always)]
        pub fn wdt_match0_1(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Watchdog Counter Action on Match.  Action is taken on the next increment after the values match (WDT_CTR1=WDT_MATCH1)."]
        #[inline(always)]
        pub fn wdt_mode1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            mcwdt_config::WdtMode1,
            mcwdt_config::WdtMode1,
            McwdtConfig_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                mcwdt_config::WdtMode1,
                mcwdt_config::WdtMode1,
                McwdtConfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Clear Watchdog Counter when WDT_CTR1==WDT_MATCH1. In other words WDT_CTR1 divides LFCLK by (WDT_MATCH1+1).\n0: Free running counter\n1: Clear on match.  In this mode, the minimum legal setting of WDT_MATCH1 is 1."]
        #[inline(always)]
        pub fn wdt_clear1(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Cascade Watchdog Counters 1,2.  Counter 2 increments the cycle after WDT_CTR1=WDT_MATCH1.  It is allowed to cascade all three WDT counters.\n0: Independent counters\n1: Cascaded counters.  When cascading all three counters, WDT_CLEAR1 must be 1."]
        #[inline(always)]
        pub fn wdt_cascade1_2(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Watchdog Counter Action on service before lower limit."]
        #[inline(always)]
        pub fn wdt_lower_mode1(
            self,
        ) -> crate::common::RegisterField<
            12,
            0x3,
            1,
            0,
            mcwdt_config::WdtLowerMode1,
            mcwdt_config::WdtLowerMode1,
            McwdtConfig_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0x3,
                1,
                0,
                mcwdt_config::WdtLowerMode1,
                mcwdt_config::WdtLowerMode1,
                McwdtConfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Carry out behavior that applies when WDT_CASCADE1_2==1.  This bit is not used when WDT_CASCADE1_2==0.\n0: carry out on counter 1 match.\n1: carry out on counter 1 roll-over."]
        #[inline(always)]
        pub fn wdt_carry1_2(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies matching behavior when WDT_CASCADE1_2==1.  When WDT_CASCADE1_2==0, this bit is not used and match is based on counter 2 alone.\n0: Match based on counter 2 alone.\n1: Match based on counter 2 and counter 1 matching simultaneously."]
        #[inline(always)]
        pub fn wdt_match1_2(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,McwdtConfig_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Watchdog Counter 2 Mode."]
        #[inline(always)]
        pub fn wdt_mode2(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x1,
            1,
            0,
            mcwdt_config::WdtMode2,
            mcwdt_config::WdtMode2,
            McwdtConfig_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x1,
                1,
                0,
                mcwdt_config::WdtMode2,
                mcwdt_config::WdtMode2,
                McwdtConfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Bit to observe for WDT_INT2:\n0: Assert after bit0 of WDT_CTR2 toggles (one int every tick)\n...\n31: Assert after bit31 of WDT_CTR2 toggles (one int every 2^31 ticks)"]
        #[inline(always)]
        pub fn wdt_bits2(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, McwdtConfig_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                24,
                0x1f,
                1,
                0,
                u8,
                u8,
                McwdtConfig_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for McwdtConfig {
        #[inline(always)]
        fn default() -> McwdtConfig {
            <crate::RegValueT<McwdtConfig_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod mcwdt_config {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WdtMode0_SPEC;
        pub type WdtMode0 = crate::EnumBitfieldStruct<u8, WdtMode0_SPEC>;
        impl WdtMode0 {
            #[doc = "Do nothing"]
            pub const NOTHING: Self = Self::new(0);

            #[doc = "Assert WDT_INTx"]
            pub const INT: Self = Self::new(1);

            #[doc = "Assert WDT Reset"]
            pub const RESET: Self = Self::new(2);

            #[doc = "Assert WDT_INTx, assert WDT Reset after 3rd unhandled interrupt"]
            pub const INT_THEN_RESET: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WdtLowerMode0_SPEC;
        pub type WdtLowerMode0 = crate::EnumBitfieldStruct<u8, WdtLowerMode0_SPEC>;
        impl WdtLowerMode0 {
            #[doc = "Do nothing"]
            pub const NOTHING: Self = Self::new(0);

            #[doc = "Assert WDT_INTx"]
            pub const INT: Self = Self::new(1);

            #[doc = "Assert WDT Reset"]
            pub const RESET: Self = Self::new(2);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WdtMode1_SPEC;
        pub type WdtMode1 = crate::EnumBitfieldStruct<u8, WdtMode1_SPEC>;
        impl WdtMode1 {
            #[doc = "Do nothing"]
            pub const NOTHING: Self = Self::new(0);

            #[doc = "Assert WDT_INTx"]
            pub const INT: Self = Self::new(1);

            #[doc = "Assert WDT Reset"]
            pub const RESET: Self = Self::new(2);

            #[doc = "Assert WDT_INTx, assert WDT Reset after 3rd unhandled interrupt"]
            pub const INT_THEN_RESET: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WdtLowerMode1_SPEC;
        pub type WdtLowerMode1 = crate::EnumBitfieldStruct<u8, WdtLowerMode1_SPEC>;
        impl WdtLowerMode1 {
            #[doc = "Do nothing"]
            pub const NOTHING: Self = Self::new(0);

            #[doc = "Assert WDT_INTx"]
            pub const INT: Self = Self::new(1);

            #[doc = "Assert WDT Reset"]
            pub const RESET: Self = Self::new(2);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WdtMode2_SPEC;
        pub type WdtMode2 = crate::EnumBitfieldStruct<u8, WdtMode2_SPEC>;
        impl WdtMode2 {
            #[doc = "Free running counter with no interrupt requests"]
            pub const NOTHING: Self = Self::new(0);

            #[doc = "Free running counter with interrupt request that occurs one LFCLK cycle after the specified bit in CTR2 toggles (see WDT_BITS2)."]
            pub const INT: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtCtl_SPEC;
    impl crate::sealed::RegSpec for McwdtCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Control"]
    pub type McwdtCtl = crate::RegValueT<McwdtCtl_SPEC>;

    impl McwdtCtl {
        #[doc = "Enable subcounter 0.  May take up to 2 LFCLK cycles to take effect.\n0: Counter is disabled (not clocked)\n1: Counter is enabled (counting up)"]
        #[inline(always)]
        pub fn wdt_enable0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, McwdtCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,McwdtCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Indicates actual state of counter.  May lag WDT_ENABLE0 by up to two LFCLK cycles."]
        #[inline(always)]
        pub fn wdt_enabled0(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, McwdtCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,McwdtCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Resets counter 0 back to 0000.  Hardware will reset this bit after counter was reset.  This will take up to one LFCLK cycle to take effect."]
        #[inline(always)]
        pub fn wdt_reset0(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, McwdtCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,McwdtCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable subcounter 1.  May take up to 2 LFCLK cycles to take effect.\n0: Counter is disabled (not clocked)\n1: Counter is enabled (counting up)"]
        #[inline(always)]
        pub fn wdt_enable1(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, McwdtCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,McwdtCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Indicates actual state of counter.  May lag WDT_ENABLE1 by up to two LFCLK cycles."]
        #[inline(always)]
        pub fn wdt_enabled1(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, McwdtCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9,1,0,McwdtCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Resets counter 1 back to 0000.  Hardware will reset this bit after counter was reset.  This will take up to one LFCLK cycle to take effect."]
        #[inline(always)]
        pub fn wdt_reset1(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, McwdtCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,McwdtCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable subcounter 2.  May take up to 2 LFCLK cycles to take effect.\n0: Counter is disabled (not clocked)\n1: Counter is enabled (counting up)"]
        #[inline(always)]
        pub fn wdt_enable2(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, McwdtCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,McwdtCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Indicates actual state of counter.  May lag WDT_ENABLE2 by up to two LFCLK cycles."]
        #[inline(always)]
        pub fn wdt_enabled2(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, McwdtCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17,1,0,McwdtCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Resets counter 2 back to 0000.  Hardware will reset this bit after counter was reset.  This will take up to one LFCLK cycle to take effect."]
        #[inline(always)]
        pub fn wdt_reset2(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, McwdtCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,McwdtCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for McwdtCtl {
        #[inline(always)]
        fn default() -> McwdtCtl {
            <crate::RegValueT<McwdtCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtIntr_SPEC;
    impl crate::sealed::RegSpec for McwdtIntr_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Register"]
    pub type McwdtIntr = crate::RegValueT<McwdtIntr_SPEC>;

    impl McwdtIntr {
        #[doc = "MCWDT Interrupt Request for sub-counter 0.  This bit is set by hardware as configured by this registers.  This bit must be cleared by firmware.  Clearing this bit also prevents Reset from happening when WDT_MODE0=3."]
        #[inline(always)]
        pub fn mcwdt_int0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, McwdtIntr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,McwdtIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "MCWDT Interrupt Request for sub-counter 1.  This bit is set by hardware as configured by this registers.  This bit must be cleared by firmware.  Clearing this bit also prevents Reset from happening when WDT_MODE1=3."]
        #[inline(always)]
        pub fn mcwdt_int1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, McwdtIntr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,McwdtIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "MCWDT Interrupt Request for sub-counter 2.  This bit is set by hardware as configured by this registers.  This bit must be cleared by firmware.  Clearing this bit also prevents Reset from happening when WDT_MODE2=3."]
        #[inline(always)]
        pub fn mcwdt_int2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, McwdtIntr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,McwdtIntr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for McwdtIntr {
        #[inline(always)]
        fn default() -> McwdtIntr {
            <crate::RegValueT<McwdtIntr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtIntrSet_SPEC;
    impl crate::sealed::RegSpec for McwdtIntrSet_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Set Register"]
    pub type McwdtIntrSet = crate::RegValueT<McwdtIntrSet_SPEC>;

    impl McwdtIntrSet {
        #[doc = "Set interrupt for MCWDT_INT0"]
        #[inline(always)]
        pub fn mcwdt_int0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, McwdtIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,McwdtIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Set interrupt for MCWDT_INT1"]
        #[inline(always)]
        pub fn mcwdt_int1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, McwdtIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,McwdtIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Set interrupt for MCWDT_INT2"]
        #[inline(always)]
        pub fn mcwdt_int2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, McwdtIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,McwdtIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for McwdtIntrSet {
        #[inline(always)]
        fn default() -> McwdtIntrSet {
            <crate::RegValueT<McwdtIntrSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtIntrMask_SPEC;
    impl crate::sealed::RegSpec for McwdtIntrMask_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Mask Register"]
    pub type McwdtIntrMask = crate::RegValueT<McwdtIntrMask_SPEC>;

    impl McwdtIntrMask {
        #[doc = "Mask for sub-counter 0. This controls if the interrupt is forwarded to the CPU.\n0: Interrupt is masked (not forwarded).\n1: Interrupt is forwarded."]
        #[inline(always)]
        pub fn mcwdt_int0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, McwdtIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,McwdtIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for sub-counter 1. This controls if the interrupt is forwarded to the CPU.\n0: Interrupt is masked (not forwarded).\n1: Interrupt is forwarded."]
        #[inline(always)]
        pub fn mcwdt_int1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, McwdtIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,McwdtIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for sub-counter 2. This controls if the interrupt is forwarded to the CPU.\n0: Interrupt is masked (not forwarded).\n1: Interrupt is forwarded."]
        #[inline(always)]
        pub fn mcwdt_int2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, McwdtIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,McwdtIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for McwdtIntrMask {
        #[inline(always)]
        fn default() -> McwdtIntrMask {
            <crate::RegValueT<McwdtIntrMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtIntrMasked_SPEC;
    impl crate::sealed::RegSpec for McwdtIntrMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Interrupt Masked Register"]
    pub type McwdtIntrMasked = crate::RegValueT<McwdtIntrMasked_SPEC>;

    impl McwdtIntrMasked {
        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn mcwdt_int0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, McwdtIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<0,1,0,McwdtIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn mcwdt_int1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, McwdtIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<1,1,0,McwdtIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn mcwdt_int2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, McwdtIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<2,1,0,McwdtIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for McwdtIntrMasked {
        #[inline(always)]
        fn default() -> McwdtIntrMasked {
            <crate::RegValueT<McwdtIntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct McwdtLock_SPEC;
    impl crate::sealed::RegSpec for McwdtLock_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Lock Register"]
    pub type McwdtLock = crate::RegValueT<McwdtLock_SPEC>;

    impl McwdtLock {
        #[doc = "Prohibits writing control and configuration registers related to this MCWDT when not equal 0 (as specified in the other register descriptions).  Requires at least two different writes to unlock.\nNote that this field is 2 bits to force multiple writes only.  Each MCWDT has a separate local lock.  LFCLK settings are locked by the global WDT_LOCK register, and this register has no effect on that."]
        #[inline(always)]
        pub fn mcwdt_lock(
            self,
        ) -> crate::common::RegisterField<
            30,
            0x3,
            1,
            0,
            mcwdt_lock::McwdtLock,
            mcwdt_lock::McwdtLock,
            McwdtLock_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                30,
                0x3,
                1,
                0,
                mcwdt_lock::McwdtLock,
                mcwdt_lock::McwdtLock,
                McwdtLock_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for McwdtLock {
        #[inline(always)]
        fn default() -> McwdtLock {
            <crate::RegValueT<McwdtLock_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod mcwdt_lock {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct McwdtLock_SPEC;
        pub type McwdtLock = crate::EnumBitfieldStruct<u8, McwdtLock_SPEC>;
        impl McwdtLock {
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
    pub struct McwdtLowerLimit_SPEC;
    impl crate::sealed::RegSpec for McwdtLowerLimit_SPEC {
        type DataType = u32;
    }

    #[doc = "Multi-Counter Watchdog Counter Lower Limit Register"]
    pub type McwdtLowerLimit = crate::RegValueT<McwdtLowerLimit_SPEC>;

    impl McwdtLowerLimit {
        #[doc = "Lower limit for sub-counter 0 of this MCWDT"]
        #[inline(always)]
        pub fn wdt_lower_limit0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            McwdtLowerLimit_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                McwdtLowerLimit_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Lower limit for sub-counter 1 of this MCWDT"]
        #[inline(always)]
        pub fn wdt_lower_limit1(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            McwdtLowerLimit_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                McwdtLowerLimit_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for McwdtLowerLimit {
        #[inline(always)]
        fn default() -> McwdtLowerLimit {
            <crate::RegValueT<McwdtLowerLimit_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
