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
#[doc = r"SRSS Core Registers"]
unsafe impl ::core::marker::Send for super::Srss {}
unsafe impl ::core::marker::Sync for super::Srss {}
impl super::Srss {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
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

    #[doc = "High Voltage / Low Voltage Detector (HVLVD) Status Register"]
    #[inline(always)]
    pub const fn pwr_lvd_status(
        &self,
    ) -> &'static crate::common::Reg<self::PwrLvdStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PwrLvdStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(832usize),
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

    #[doc = "Decoded Life Cycle Stage Data Register"]
    #[inline(always)]
    pub const fn decoded_lcs_data(
        &self,
    ) -> &'static crate::common::Reg<self::DecodedLcsData_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DecodedLcsData_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1088usize),
            )
        }
    }

    #[doc = "Hibernate Data Register"]
    #[inline(always)]
    pub const fn pwr_hib_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::PwrHibData_SPEC, crate::common::RW>,
        32,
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

    #[doc = "SECURE TEST and FIRMWARE TEST Key control register"]
    #[inline(always)]
    pub const fn tst_xres_secure(
        &self,
    ) -> &'static crate::common::Reg<self::TstXresSecure_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TstXresSecure_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2324usize),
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
                self._svd2pac_as_ptr().add(4864usize),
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
                self._svd2pac_as_ptr().add(4868usize),
            )
        }
    }

    #[doc = "Alternate High Frequency Clock Control Register"]
    #[inline(always)]
    pub const fn clk_althf_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClkAlthfCtl_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1310usize))
        }
    }

    #[doc = "ECO Prescaler Configuration Register"]
    #[inline(always)]
    pub const fn clk_eco_prescale(
        &self,
    ) -> &'static crate::common::Reg<self::ClkEcoPrescale_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkEcoPrescale_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4896usize),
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
                self._svd2pac_as_ptr().add(4928usize),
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
                self._svd2pac_as_ptr().add(4932usize),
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
                self._svd2pac_as_ptr().add(4976usize),
            )
        }
    }

    #[doc = "Precision ILO Status Register"]
    #[inline(always)]
    pub const fn clk_pilo_status(
        &self,
    ) -> &'static crate::common::Reg<self::ClkPiloStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ClkPiloStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4980usize),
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
                self._svd2pac_as_ptr().add(4992usize),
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
                self._svd2pac_as_ptr().add(4996usize),
            )
        }
    }

    #[doc = "WCO Configuration Register"]
    #[inline(always)]
    pub const fn clk_wco_config(
        &self,
    ) -> &'static crate::common::Reg<self::ClkWcoConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClkWcoConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5008usize),
            )
        }
    }

    #[doc = "WCO Status Register"]
    #[inline(always)]
    pub const fn clk_wco_status(
        &self,
    ) -> &'static crate::common::Reg<self::ClkWcoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ClkWcoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5012usize),
            )
        }
    }

    #[doc = "Select CSV Reference clock for Active domain"]
    #[inline(always)]
    pub const fn csv_ref_sel(
        &self,
    ) -> &'static crate::common::Reg<self::CsvRefSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CsvRefSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5376usize),
            )
        }
    }

    #[doc = "Select CSV Reference clock for LF clock"]
    #[inline(always)]
    pub const fn csv_lf_ref_sel(
        &self,
    ) -> &'static crate::common::Reg<self::CsvLfRefSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CsvLfRefSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5408usize),
            )
        }
    }

    #[doc = "Select CSV Reference clock for PILO clock"]
    #[inline(always)]
    pub const fn csv_pilo_ref_sel(
        &self,
    ) -> &'static crate::common::Reg<self::CsvPiloRefSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CsvPiloRefSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5440usize),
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
                self._svd2pac_as_ptr().add(7120usize),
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
                self._svd2pac_as_ptr().add(7124usize),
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
                self._svd2pac_as_ptr().add(7140usize),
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
                self._svd2pac_as_ptr().add(7172usize),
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
                self._svd2pac_as_ptr().add(7184usize),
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
                self._svd2pac_as_ptr().add(7188usize),
            )
        }
    }

    #[doc = "Core Buck Deepsleep Control Register"]
    #[inline(always)]
    pub const fn pwr_cbuck_dpslp_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrCbuckDpslpCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrCbuckDpslpCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7196usize),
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
                self._svd2pac_as_ptr().add(7200usize),
            )
        }
    }

    #[doc = "RETLDO Control Register"]
    #[inline(always)]
    pub const fn pwr_retldo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrRetldoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrRetldoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7204usize),
            )
        }
    }

    #[doc = "SRAMLDO Control Register"]
    #[inline(always)]
    pub const fn pwr_sramldo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrSramldoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrSramldoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7208usize),
            )
        }
    }

    #[doc = "MISCLDO Control Register"]
    #[inline(always)]
    pub const fn pwr_miscldo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrMiscldoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrMiscldoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(7216usize),
            )
        }
    }

    #[doc = "PMU Trim Register 0"]
    #[inline(always)]
    pub const fn pwr_trim_pmu_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrTrimPmuCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8464usize),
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
                self._svd2pac_as_ptr().add(12320usize),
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

    #[doc = "ECO Configuration"]
    #[inline(always)]
    pub const fn clk_eco(self) -> crate::srss::ClkEco {
        unsafe { crate::srss::_ClkEco::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(4960usize)) }
    }

    #[doc = "Clock Supervisor (CSV) registers for Root clocks"]
    #[inline(always)]
    pub const fn csv_hf(self) -> crate::srss::CsvHf {
        unsafe { crate::srss::_CsvHf::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5120usize)) }
    }

    #[doc = "CSV registers for the CSV Reference clock"]
    #[inline(always)]
    pub const fn csv_ref(self) -> crate::srss::CsvRef {
        unsafe { crate::srss::_CsvRef::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5392usize)) }
    }

    #[doc = "CSV registers for LF clock"]
    #[inline(always)]
    pub const fn csv_lf(self) -> crate::srss::CsvLf {
        unsafe { crate::srss::_CsvLf::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(5424usize)) }
    }

    #[doc = "DPLL LP Configuration Register"]
    #[inline(always)]
    pub fn clk_dpll_lp(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::_ClkDpllLp, 2, 0x20> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1600usize))
        }
    }

    #[doc = "DPLL HP Configuration Register"]
    #[inline(always)]
    pub const fn clk_dpll_hp(self) -> crate::srss::ClkDpllHp {
        unsafe { crate::srss::_ClkDpllHp::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(6144usize)) }
    }

    #[doc = "DPLL LP Trims"]
    #[inline(always)]
    pub fn clk_trim_dpll_lp(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::_ClkTrimDpllLp, 2, 0x20> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x3200usize))
        }
    }

    #[doc = "SRAM Trim registers"]
    #[inline(always)]
    pub const fn ram_trim(self) -> crate::srss::RamTrim {
        unsafe { crate::srss::_RamTrim::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(16384usize)) }
    }

    #[doc = "Multi-Counter Watchdog Timer (Type A)"]
    #[inline(always)]
    pub fn mcwdt_struct(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::_McwdtStruct, 2, 0x40> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xd000usize))
        }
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

        #[doc = "IHO - Internal High-speed Oscillator"]
        pub const HFSRC_0: Self = Self::new(1);

        #[doc = "EXTCLK - External Clock Pin"]
        pub const HFSRC_1: Self = Self::new(2);

        #[doc = "ECO - External-Crystal Oscillator (Product Specific)"]
        pub const HFSRC_2: Self = Self::new(3);

        #[doc = "IMO - Internal R/C Oscillator (Product Specific)"]
        pub const HFSRC_3: Self = Self::new(4);

        #[doc = "ALTHF0 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const HFSRC_4: Self = Self::new(5);

        #[doc = "ALTHF1 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const HFSRC_5: Self = Self::new(6);

        #[doc = "N/A"]
        pub const HFSRC_6: Self = Self::new(7);

        #[doc = "Timer clock.  It is grouped with the fast clocks because it may be a gated version of a fast clock, and therefore may have a short high pulse."]
        pub const TIMERCLK: Self = Self::new(8);

        #[doc = "Selects the clock path chosen by PATH_SEL0 field"]
        pub const PATH_SEL_0: Self = Self::new(9);

        #[doc = "Selects the output of the HFCLK_SEL0 mux"]
        pub const HFCLK_SEL_0: Self = Self::new(10);

        #[doc = "Selects the output of CLK_OUTPUT_SLOW.SLOW_SEL0"]
        pub const SLOW_SEL_0: Self = Self::new(11);

        #[doc = "clk_pwr: used for PPU and related components"]
        pub const PWR: Self = Self::new(12);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct FastSel1_SPEC;
    pub type FastSel1 = crate::EnumBitfieldStruct<u8, FastSel1_SPEC>;
    impl FastSel1 {
        #[doc = "Disabled - output is 0.  For power savings, clocks are blocked before entering any muxes, including PATH_SEL1 and HFCLK_SEL1."]
        pub const NC: Self = Self::new(0);

        #[doc = "IHO - Internal High-speed Oscillator"]
        pub const HFSRC_0: Self = Self::new(1);

        #[doc = "EXTCLK - External Clock Pin"]
        pub const HFSRC_1: Self = Self::new(2);

        #[doc = "ECO - External-Crystal Oscillator (Product Specific)"]
        pub const HFSRC_2: Self = Self::new(3);

        #[doc = "IMO - Internal R/C Oscillator (Product Specific)"]
        pub const HFSRC_3: Self = Self::new(4);

        #[doc = "ALTHF0 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const HFSRC_4: Self = Self::new(5);

        #[doc = "ALTHF1 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const HFSRC_5: Self = Self::new(6);

        #[doc = "N/A"]
        pub const HFSRC_6: Self = Self::new(7);

        #[doc = "Timer clock.  It is grouped with the fast clocks because it may be a gated version of a fast clock, and therefore may have a short high pulse."]
        pub const TIMERCLK: Self = Self::new(8);

        #[doc = "Selects the clock path chosen by PATH_SEL1 field"]
        pub const PATH_SEL_1: Self = Self::new(9);

        #[doc = "Selects the output of the HFCLK_SEL1 mux"]
        pub const HFCLK_SEL_1: Self = Self::new(10);

        #[doc = "Selects the output of CLK_OUTPUT_SLOW.SLOW_SEL1"]
        pub const SLOW_SEL_1: Self = Self::new(11);

        #[doc = "clk_pwr: used for PPU and related components"]
        pub const PWR: Self = Self::new(12);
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

        #[doc = "Root of the RTC clock tree"]
        pub const CLK_RTC: Self = Self::new(3);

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

        #[doc = "ECO Prescaler (ECO_PRESCALER)"]
        pub const ECO_PRESCALER: Self = Self::new(9);

        #[doc = "Medium Frequency clock tree (MF)"]
        pub const MF: Self = Self::new(10);

        #[doc = "N/A"]
        pub const RSVD_1: Self = Self::new(11);

        #[doc = "N/A"]
        pub const RSVD_2: Self = Self::new(12);

        #[doc = "N/A"]
        pub const RSVD_3: Self = Self::new(13);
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

        #[doc = "Root of the RTC clock tree"]
        pub const CLK_RTC: Self = Self::new(3);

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

        #[doc = "ECO Prescaler (ECO_PRESCALER)"]
        pub const ECO_PRESCALER: Self = Self::new(9);

        #[doc = "Medium Frequency clock tree (MF)"]
        pub const MF: Self = Self::new(10);

        #[doc = "N/A"]
        pub const RSVD_1: Self = Self::new(11);

        #[doc = "N/A"]
        pub const RSVD_2: Self = Self::new(12);

        #[doc = "N/A"]
        pub const RSVD_3: Self = Self::new(13);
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

    #[doc = "Reset clock calibration logic for window mode. This can be used to recover from unexpected conditions, such as no clock present on counter #1.\nWhen entering window mode, set this bit, then set CLK_CAL_TEST.CAL_WINDOW_SEL=1, then clear this bit. It takes 3 clock cycles for this reset to propagate. A new calibration cannot start during this time."]
    #[inline(always)]
    pub fn cal_reset(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ClkCalCnt1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,ClkCalCnt1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Status bit indicating that a posedge was detected by counter #1 (does not apply when CLK_CAL_TEST.CAL_WINDOW_SEL = 1).  If this bit never asserts, there is no clock on counter #1 and CAL_COUNTER_DONE will stay low indefinitely.  This can be recovered with CAL_RESET."]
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

    #[doc = "CSV_LF Interrupt Request.  This bit is set when LFCLK is below or above the expected limit"]
    #[inline(always)]
    pub fn csv_lf(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SrssIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, SrssIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CSV_PILO Interrupt Request.  This bit is set when PILO clock is below or above the expected limit"]
    #[inline(always)]
    pub fn csv_pilo(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, SrssIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, SrssIntr_SPEC, crate::common::RW>::from_register(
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

    #[doc = "Set interrupt for CSV_LF"]
    #[inline(always)]
    pub fn csv_lf(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SrssIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,SrssIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Set interrupt for CSV_PILO"]
    #[inline(always)]
    pub fn csv_pilo(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, SrssIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,SrssIntrSet_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Mask for interrupt for CSV_LF"]
    #[inline(always)]
    pub fn csv_lf(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SrssIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,SrssIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for interrupt for CSV_PILO"]
    #[inline(always)]
    pub fn csv_pilo(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, SrssIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,SrssIntrMask_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn csv_lf(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SrssIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,SrssIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn csv_pilo(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, SrssIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,SrssIntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
    #[doc = "Interrupt for low voltage detector OVDVCCD.  The OVD status should be cleared in PWR_SSV_STATUS before clearing this interrupt."]
    #[inline(always)]
    pub fn ovdvccd(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssAintr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SrssAintr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interrupt for low voltage detector HVLVD"]
    #[inline(always)]
    pub fn hvlvd(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintr_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Set interrupt for low voltage detector OVDVCCD. Note that the PWR_OVD_CTL.OVDVCCD_ACTION must be set to Interrupt for this SET functionality to work."]
    #[inline(always)]
    pub fn ovdvccd(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssAintrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SrssAintrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Set interrupt for low voltage detector HVLVD. Note that the PWR_LVD_CTL.HVLVD_ACTION must be set to Interrupt for this SET functionality to work."]
    #[inline(always)]
    pub fn hvlvd(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintrSet_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Mask for low voltage detector OVDVCCD"]
    #[inline(always)]
    pub fn ovdvccd(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssAintrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SrssAintrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for low voltage detector HVLVD"]
    #[inline(always)]
    pub fn hvlvd(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintrMask_SPEC,crate::common::RW>::from_register(self,0)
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
    pub fn ovdvccd(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SrssAintrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,SrssAintrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn hvlvd(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SrssAintrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,SrssAintrMasked_SPEC,crate::common::R>::from_register(self,0)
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
pub struct PwrLvdStatus_SPEC;
impl crate::sealed::RegSpec for PwrLvdStatus_SPEC {
    type DataType = u32;
}

#[doc = "High Voltage / Low Voltage Detector (HVLVD) Status Register"]
pub type PwrLvdStatus = crate::RegValueT<PwrLvdStatus_SPEC>;

impl PwrLvdStatus {
    #[doc = "HVLVD output.\n0: below voltage threshold\n1: above voltage threshold"]
    #[inline(always)]
    pub fn hvlvd_ok(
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
pub struct BootDlmCtl_SPEC;
impl crate::sealed::RegSpec for BootDlmCtl_SPEC {
    type DataType = u32;
}

#[doc = "Debug Control Register"]
pub type BootDlmCtl = crate::RegValueT<BootDlmCtl_SPEC>;

impl BootDlmCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn request(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, BootDlmCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,BootDlmCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Notify RAM application that input parameters are valid for processing: \n       0 - the input parameters are not available.\n       1 - the input parameters are available (ready) for processing."]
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
    #[doc = "RAM application execution status or debug certificate validation status depends on DEBUG_TST_CTL.REQUEST. This status can be read by the debugger using Sys-AP or user application when RAM application completes with system reset. This field survives some resets, including a system reset"]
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
pub struct DecodedLcsData_SPEC;
impl crate::sealed::RegSpec for DecodedLcsData_SPEC {
    type DataType = u32;
}

#[doc = "Decoded Life Cycle Stage Data Register"]
pub type DecodedLcsData = crate::RegValueT<DecodedLcsData_SPEC>;

impl DecodedLcsData {
    #[doc = "Indicates status of LCS \'K\' bit. 00=Unprogrammed, 11=Valid, 10/01=Invalid"]
    #[inline(always)]
    pub fn k_code(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DecodedLcsData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,DecodedLcsData_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates status of LCS \'P\' bit*. 00=Unprogrammed, 11=Valid, 10/01=Invalid.\nWill be \'11\' if R_CODE is set in RMA LCS"]
    #[inline(always)]
    pub fn p_code(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, DecodedLcsData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,DecodedLcsData_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates status of LCS \'S\' bit*. 00=Unprogrammed, 11=Valid, 10/01=Invalid.\nWill be \'11\' if R_CODE is set in RMA LCS"]
    #[inline(always)]
    pub fn s_code(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, DecodedLcsData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,DecodedLcsData_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates status of LCS \'N\' bit*. 00=Unprogrammed, 11=Valid, 10/01=Invalid.\nWill be \'00\' if R_CODE is set in RMA LCS"]
    #[inline(always)]
    pub fn n_code(
        self,
    ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, DecodedLcsData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<6,0x3,1,0,u8,u8,DecodedLcsData_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates status of LCS \'R\' bit. 00=Unprogrammed, 11=Valid, 10/01=Invalid"]
    #[inline(always)]
    pub fn r_code(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, DecodedLcsData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,DecodedLcsData_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates status of LCS \'B\' bit. 00=Unprogrammed, 11=Valid, 10/01=Invalid"]
    #[inline(always)]
    pub fn b_code(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, DecodedLcsData_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<10,0x3,1,0,u8,u8,DecodedLcsData_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DecodedLcsData {
    #[inline(always)]
    fn default() -> DecodedLcsData {
        <crate::RegValueT<DecodedLcsData_SPEC> as RegisterValue<_>>::new(2730)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrHibData_SPEC;
impl crate::sealed::RegSpec for PwrHibData_SPEC {
    type DataType = u32;
}

#[doc = "Hibernate Data Register"]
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
    #[doc = "When set, HIBERNATE will wakeup for the assigned source  The number and assignment of HIBERNATE wakeup sources are product-specific."]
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

    #[doc = "When set, HIBERNATE will wakeup for CSV_RTC detection."]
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
    #[doc = "Each bit selects the polarity for the corresponding HIBERNATE wakeup source.  The number and assignment of wakeup sources are product-specific.\n0: Wakes when unmasked input is 0.\n1: Wakes when unmasked input is 1."]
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
    #[doc = "Each bit indicates a HIBERNATE wakeup cause.  The number and assigment of wakeup sources are product-specific.  For each bit, writing a 1 clears the cause flag."]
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

    #[doc = "Indicates CSV_RTC wakeup cause.  The related fault must be handled before this bit can be cleared."]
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
pub struct PwrCtl_SPEC;
impl crate::sealed::RegSpec for PwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Control"]
pub type PwrCtl = crate::RegValueT<PwrCtl_SPEC>;

impl PwrCtl {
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
    #[doc = "Indicates that the normal mode of the voltage reference is ready."]
    #[inline(always)]
    pub fn refsys_vref_ok(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Disable the voltage reference buffer.  Firmware should only disable the buffer when there is no connected circuit that is using it.  SRSS circuits that require it are the DPLL and ECO.  A particular product may have circuits outside the SRSS that use the buffer.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset."]
    #[inline(always)]
    pub fn refsys_vbuf_dis(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates that the voltage reference buffer is ready.  Due to synchronization delays, it may take two IHO clock cycles for hardware to clear this bit after asserting REFVBUF_DIS=1."]
    #[inline(always)]
    pub fn refsys_vrefbuf_ok(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates that the current reference is ready.  Due to synchronization delays, it may take two IHO clock cycles for hardware to clear this bit after asserting REFI_DIS=1."]
    #[inline(always)]
    pub fn refsys_iref_ok(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, PwrCtl2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25, 1, 0, PwrCtl2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Control the power mode of the POR/BOD circuits in DEEPSLEEP modes.  The value in this register is ignored and normal mode is used until LPM_READY==1.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.\n0: POR/BOD circuits operate in normal mode during DEEPSLEEP.\n1: POR/BOD circuits operate in low power mode during DEEPSLEEP.  Response time is reduced to save current."]
    #[inline(always)]
    pub fn porbod_lpmode(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Control the circuit-level power mode of the Bandgap Reference circuits for DEEPSLEEP.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.  This requires CLK_LF to be operating properly, and it is SW\'s responsibility to ensure CLK_LF is correctly configured. Note that CLK_LF may be sourced from WCO, ILO, or PILO. When changing back to continuous operation, keep CLK_LF enabled for at least 5 cycles after clearing this bit to allow for internal synchronization.\nThe setting is ignored during ACTIVE mode.\n0: Bandgap Reference uses the normal settings.\n1: Bandgap Reference uses the low power sample and hold circuits."]
    #[inline(always)]
    pub fn bgref_lpmode(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Controls whether mode and state of GPIOs and SIOs in Power Domain 0 are frozen.  This is intended to be used as part of the DEEPSLEEP-RAM and DEEPSLEEP-OFF entry and exit sequences.  It is set by HW when PD0 enters DEEPSLEEP-RAM and DEEPSLEEP-OFF modes.   Writing a 1 clears freeze and GPIOs and SIOs resume normal operation."]
    #[inline(always)]
    pub fn freeze_dpslp(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, PwrCtl2_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Controls whether mode and state of GPIOs and SIOs in Power Domain 1 are frozen.  This is intended to be used as part of the DEEPSLEEP-RAM and DEEPSLEEP-OFF entry and exit sequences.  It is set by HW when PD1 enters DEEPSLEEP-RAM and DEEPSLEEP-OFF modes.   Writing a 1 clears freeze and GPIOs and SIOs resume normal operation."]
    #[inline(always)]
    pub fn freeze_dpslp_pd1(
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
        <crate::RegValueT<PwrCtl2_SPEC> as RegisterValue<_>>::new(2147483648)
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
    #[doc = "Contains a 8-bit token that is retained through a HIBERNATE/WAKEUP sequence that can be used by firmware to differentiate WAKEUP from a general RESET event.  Note that waking up from HIBERNATE using XRES,or a WDT reset will reset this register."]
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
pub struct PwrLvdCtl_SPEC;
impl crate::sealed::RegSpec for PwrLvdCtl_SPEC {
    type DataType = u32;
}

#[doc = "High Voltage / Low Voltage Detector (HVLVD) Configuration Register"]
pub type PwrLvdCtl = crate::RegValueT<PwrLvdCtl_SPEC>;

impl PwrLvdCtl {
    #[doc = "Threshold selection for HVLVD.  Disable the detector (HVLVD_EN=0) before changing the threshold.\n0: rise=2.78V (nom), fall=2.75V (nom)\n1: rise=2.88V (nom), fall=2.85V (nom)\n2: rise=2.98V (nom), fall=2.95V (nom)\n3: rise=3.08V (nom), fall=3.05V (nom)\n4: rise=3.18V (nom), fall=3.15V (nom)"]
    #[inline(always)]
    pub fn hvlvd_tripsel(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "1 = Enable HVLVD voltage monitor during Deepsleep if HVLVD_EN=1, but the response will be slowed to save power.  0 = HVLVD does not function during DEEPSLEEP, but it automatically returns to its configured setting after DEEPSLEEP wakeup."]
    #[inline(always)]
    pub fn hvlvd_dpslp_en(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable HVLVD voltage monitor.  Do not change other HVLVD settings when enabled."]
    #[inline(always)]
    pub fn hvlvd_en(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, PwrLvdCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,PwrLvdCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sets which edge(s) will trigger an action when the threshold is crossed."]
    #[inline(always)]
    pub fn hvlvd_edge_sel(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x3,
        1,
        0,
        pwr_lvd_ctl::HvlvdEdgeSel,
        pwr_lvd_ctl::HvlvdEdgeSel,
        PwrLvdCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x3,
            1,
            0,
            pwr_lvd_ctl::HvlvdEdgeSel,
            pwr_lvd_ctl::HvlvdEdgeSel,
            PwrLvdCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Action taken when the threshold is crossed in the programmed directions(s)"]
    #[inline(always)]
    pub fn hvlvd_action(
        self,
    ) -> crate::common::RegisterField<
        18,
        0x1,
        1,
        0,
        pwr_lvd_ctl::HvlvdAction,
        pwr_lvd_ctl::HvlvdAction,
        PwrLvdCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            18,
            0x1,
            1,
            0,
            pwr_lvd_ctl::HvlvdAction,
            pwr_lvd_ctl::HvlvdAction,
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
    pub struct HvlvdEdgeSel_SPEC;
    pub type HvlvdEdgeSel = crate::EnumBitfieldStruct<u8, HvlvdEdgeSel_SPEC>;
    impl HvlvdEdgeSel {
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
    pub struct HvlvdAction_SPEC;
    pub type HvlvdAction = crate::EnumBitfieldStruct<u8, HvlvdAction_SPEC>;
    impl HvlvdAction {
        #[doc = "Generate an interrupt"]
        pub const INTERRUPT: Self = Self::new(0);

        #[doc = "Generate a fault"]
        pub const FAULT: Self = Self::new(1);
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
        #[doc = "IHO - Internal High-speed Oscillator"]
        pub const HFSRC_0: Self = Self::new(0);

        #[doc = "EXTCLK - External Clock Pin"]
        pub const HFSRC_1: Self = Self::new(1);

        #[doc = "ECO - External-Crystal Oscillator (Product Specific)"]
        pub const HFSRC_2: Self = Self::new(2);

        #[doc = "IMO - Internal R/C Oscillator (Product Specific)"]
        pub const HFSRC_3: Self = Self::new(3);

        #[doc = "ALTHF0 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const HFSRC_4: Self = Self::new(4);

        #[doc = "ALTHF1 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const HFSRC_5: Self = Self::new(5);

        #[doc = "N/A"]
        pub const HFSRC_6: Self = Self::new(6);

        #[doc = "DSI_MUX - Output of DSI mux for this path.  Using a DSI source directly as root of HFCLK will result in undefined behavior."]
        pub const HFSRC_7: Self = Self::new(7);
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
    #[doc = "Selects a clock path for HFCLK<k> and SRSS DSI input <k>.  The output of this mux goes to the direct mux (see CLK_DIRECT_SELECT).  Use CLK_SELECT_PATH\\[i\\] to configure the desired path.  The number of clock paths is product-specific, and selecting an unimplemented path is not supported.  Some paths may have PLL available (product-specific), and the control and bypass mux selections of these are in other registers.  Configure a PLL using the related CLK_PLL_CONFIG\\[k\\] register.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.  It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time. When switching to a different clock source, ensure that the ROOT_DIV is set to an appropriate value BEFORE changing the ROOT_MUX to avoid a temporary over/under-shoot in clock frequency that will occur if both fields are changed at the same time."]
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

    #[doc = "Selects predivider value for this clock root and DSI input.  This divider is after DIRECT_MUX.  For products with DSI, the output of this mux is routed to DSI for use as a signal.  For products with clock supervision, the output of this mux is the monitored clock for CSV_HF<k>."]
    #[inline(always)]
    pub fn root_div(
        self,
    ) -> crate::common::RegisterField<
        8,
        0xf,
        1,
        0,
        clk_root_select::RootDiv,
        clk_root_select::RootDiv,
        ClkRootSelect_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0xf,
            1,
            0,
            clk_root_select::RootDiv,
            clk_root_select::RootDiv,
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
    pub struct RootDiv_SPEC;
    pub type RootDiv = crate::EnumBitfieldStruct<u8, RootDiv_SPEC>;
    impl RootDiv {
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
    #[doc = "Direct selection mux that allows IHO to bypass most of the clock mux structure.    For products with multiple regulators, this mux can be used to reduce current without requiring significant reconfiguration of the clocking network.  The default value of HFCLK<0>==ROOT_MUX, and the default value for other clock trees is product-specific."]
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
        #[doc = "Select IHO"]
        pub const IHO: Self = Self::new(0);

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
        #[doc = "PILO - Precision ILO, if present."]
        pub const PILO: Self = Self::new(0);

        #[doc = "WCO - Watch-Crystal Oscillator.  Requires properly configured (including external watch crystal, if used), if present"]
        pub const WCO: Self = Self::new(1);

        #[doc = "ALTLF - Alternate Low-Frequency Clock.  Capability is product-specific"]
        pub const ALTLF: Self = Self::new(2);

        #[doc = "ECO_PRESCALER - External-Crystal Oscillator after prescaling, if present.  Does not work in DEEPSLEEP or HIBERNATE modes.  Intended for applications that operate in ACTIVE/SLEEP modes only.  This option is only valid when ECO is present in the product. User must ensure that the CLK_ECO_PRESCALE is configured to generate a 32KHz clock when using this option."]
        pub const ECO_PRESCALER: Self = Self::new(3);

        #[doc = "ILO - Internal Low-speed Oscillator, if present"]
        pub const ILO: Self = Self::new(4);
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
        <crate::RegValueT<ClkMfSelect_SPEC> as RegisterValue<_>>::new(4)
    }
}
pub mod clk_mf_select {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct MfclkSel_SPEC;
    pub type MfclkSel = crate::EnumBitfieldStruct<u8, MfclkSel_SPEC>;
    impl MfclkSel {
        #[doc = "Internal Main Oscillator (IMO).  DEEPSLEEP compatibility is product-specific.  See CLK_IMO_CONFIG for capability of this product."]
        pub const IMO: Self = Self::new(0);

        #[doc = "ILO - Internal Low-speed Oscillator."]
        pub const ILO: Self = Self::new(1);

        #[doc = "WCO - Watch-Crystal Oscillator, if present."]
        pub const WCO: Self = Self::new(2);

        #[doc = "ALTLF - Alternate Low-Frequency Clock.  Capability is product-specific"]
        pub const ALTLF: Self = Self::new(3);

        #[doc = "PILO - Precision ILO, if present."]
        pub const PILO: Self = Self::new(4);

        #[doc = "ECO_PRESCALER - External-Crystal Oscillator, if present, after prescaling in CLK_ECO_PRESCALE.  Intended for applications that operate in ACTIVE/SLEEP modes only.  Does not work in DEEPSLEEP mode."]
        pub const ECO_PRESCALER: Self = Self::new(5);

        #[doc = "IHO clock. MFCLK_DIV should be >0 to achieve MF frequency.  DEEPSLEEP compatibility is product-specific.  See CLK_IHO_CONFIG for capability of this product."]
        pub const IHO: Self = Self::new(6);

        #[doc = "N/A"]
        pub const RSVD_2: Self = Self::new(7);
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

    #[doc = "Master enable for IMO oscillator.  Hardware will automatically disable the IMO during HIBERNATE and XRES.  It will automatically disable during DEEPSLEEP if DPSLP_ENABLE==0."]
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
        <crate::RegValueT<ClkImoConfig_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "IHO frequency  trim"]
    #[inline(always)]
    pub fn iho_trim_freq(
        self,
    ) -> crate::common::RegisterField<0, 0x7ff, 1, 0, u16, u16, ClkIhoConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7ff,1,0,u16,u16,ClkIhoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for IHO during DEEPSLEEP.  This bit configures IHO behavior during DEEPSLEEP:\n0: IHO is automatically disabled during DEEPSLEEP and enables upon wakeup;\n1: IHO is kept enabled throughout DEEPSLEEP"]
    #[inline(always)]
    pub fn dpslp_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ClkIhoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ClkIhoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkIhoConfig {
    #[inline(always)]
    fn default() -> ClkIhoConfig {
        <crate::RegValueT<ClkIhoConfig_SPEC> as RegisterValue<_>>::new(1070)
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
    #[doc = "Enable PILO.  If the PILO is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\nTo save power FW must disable PILO upon entry to Hibernate if it is not used as a Hibernate clock source.  PILO will continue to run in XRES if enabled."]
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
        <crate::RegValueT<ClkPiloConfig_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkPiloStatus_SPEC;
impl crate::sealed::RegSpec for ClkPiloStatus_SPEC {
    type DataType = u32;
}

#[doc = "Precision ILO Status Register"]
pub type ClkPiloStatus = crate::RegValueT<ClkPiloStatus_SPEC>;

impl ClkPiloStatus {
    #[doc = "Indicates the PILO is running."]
    #[inline(always)]
    pub fn pilo_ok(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkPiloStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,ClkPiloStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkPiloStatus {
    #[inline(always)]
    fn default() -> ClkPiloStatus {
        <crate::RegValueT<ClkPiloStatus_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "Enable ILO.  If the ILO is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\nTo save power, FW must disable ILO upon entry to Hibernate if it is not used as a Hibernate clock source. ILO will continue to run in XRES if enabled."]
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
    #[doc = "IL0 frequency trims.  LSB step size is 1.5 percent (typical) of the frequency.\n If the ILO is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register."]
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
pub struct ClkWcoConfig_SPEC;
impl crate::sealed::RegSpec for ClkWcoConfig_SPEC {
    type DataType = u32;
}

#[doc = "WCO Configuration Register"]
pub type ClkWcoConfig = crate::RegValueT<ClkWcoConfig_SPEC>;

impl ClkWcoConfig {
    #[doc = "Watch-crystal oscillator (WCO) enable.  If there is an RTC write in progress and WCO is the clock source for clk_rtc when this bit is cleared, the WCO will be internally kept on until the write completes.\nAfter enabling the WCO software must wait until CLK_WCO_STATUS.WCO_OK=1 before configuring any component that depends on clk_lf/clk_rtc, like for example RTC or WDTs. \nIf the BAK (RTC) is the selected source for WDT, writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register."]
    #[inline(always)]
    pub fn wco_en(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, ClkWcoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,ClkWcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Clock select for RTC clock.  If the BAK (RTC) is the selected source for WDT, Writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register. Selecting a clock that is not running results in unpredictable behavior."]
    #[inline(always)]
    pub fn clk_rtc_sel(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x7,
        1,
        0,
        clk_wco_config::ClkRtcSel,
        clk_wco_config::ClkRtcSel,
        ClkWcoConfig_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x7,
            1,
            0,
            clk_wco_config::ClkRtcSel,
            clk_wco_config::ClkRtcSel,
            ClkWcoConfig_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn prescaler(
        self,
    ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, ClkWcoConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<12,0x3,1,0,u8,u8,ClkWcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Configures the WCO for different board-level connections to the WCO pins.  For example, this can be used to connect an external watch crystal oscillator instead of a watch crystal.   In all cases, the two related GPIO pins (WCO input and output pins) must be configured as analog connections using GPIO registers, and they must be hooked at the board level as described below.  Configure this field before enabling the WCO, and do not change this setting when WCO_EN=1.\nAlso if the BAK (RTC) is the selected source for WDT, Writes to this field are ignored unless the WDT is unlocked using WDT_LOCK register.\n0: Watch crystal.  Connect a 32.768 kHz watch crystal between WCO input and output pins.\n1: Clock signal, either a square wave or sine wave.  See PRESCALER field for connection information."]
    #[inline(always)]
    pub fn wco_bypass(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ClkWcoConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,ClkWcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "main amplifier gain control. Please use S22SRSSA_WCO_CALCULATOR to obtain appropriate value for the attached crystal.\nWrites to this field are ignored unless the WDT is unlocked using WDT_LOCK register"]
    #[inline(always)]
    pub fn wco_trim_gain(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, ClkWcoConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,ClkWcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn wco_ctrl_pwrmod(
        self,
    ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, ClkWcoConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3,1,0,u8,u8,ClkWcoConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkWcoConfig {
    #[inline(always)]
    fn default() -> ClkWcoConfig {
        <crate::RegValueT<ClkWcoConfig_SPEC> as RegisterValue<_>>::new(12582912)
    }
}
pub mod clk_wco_config {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct ClkRtcSel_SPEC;
    pub type ClkRtcSel = crate::EnumBitfieldStruct<u8, ClkRtcSel_SPEC>;
    impl ClkRtcSel {
        #[doc = "Watch-crystal oscillator input, available in Active, DeepSleep and Hibernate."]
        pub const WCO: Self = Self::new(0);

        #[doc = "This allows to use the LFCLK selection as an alternate backup domain clock. Note that LFCLK is only available in Active and DeepSleep power modes.\nNote that LFCLK clock glitches can propagate into the RTC logic when the clock is stopped.  For this reason, if the WCO, PILO or ILO is intended as the clock source then choose it directly instead of routing through LFCLK."]
        pub const ALTBAK: Self = Self::new(1);

        #[doc = "Internal Low frequency Oscillator, available in Active, DeepSleep, and Hibernate.  \nWith this option selected, ILO reset is suppressed in XRES/Hibernate modes."]
        pub const ILO: Self = Self::new(2);

        #[doc = "Precision internal low-speed oscillator, available in Active, DeepSleep, and  Hibernate. \nWith this option selected, PILO reset is suppressed in XRES/Hibernate modes."]
        pub const PILO: Self = Self::new(3);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(4);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkWcoStatus_SPEC;
impl crate::sealed::RegSpec for ClkWcoStatus_SPEC {
    type DataType = u32;
}

#[doc = "WCO Status Register"]
pub type ClkWcoStatus = crate::RegValueT<ClkWcoStatus_SPEC>;

impl ClkWcoStatus {
    #[doc = "Indicates that output has transitioned."]
    #[inline(always)]
    pub fn wco_ok(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, ClkWcoStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,ClkWcoStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkWcoStatus {
    #[inline(always)]
    fn default() -> ClkWcoStatus {
        <crate::RegValueT<ClkWcoStatus_SPEC> as RegisterValue<_>>::new(0)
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
        <crate::RegValueT<CsvRefSel_SPEC> as RegisterValue<_>>::new(4)
    }
}
pub mod csv_ref_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct RefMux_SPEC;
    pub type RefMux = crate::EnumBitfieldStruct<u8, RefMux_SPEC>;
    impl RefMux {
        #[doc = "IMO - Internal R/C Oscillator (product specific)"]
        pub const IMO: Self = Self::new(0);

        #[doc = "EXTCLK - External Clock Pin"]
        pub const EXTCLK: Self = Self::new(1);

        #[doc = "ECO - External-Crystal Oscillator"]
        pub const ECO: Self = Self::new(2);

        #[doc = "ALTHF0 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const ALTHF_0: Self = Self::new(3);

        #[doc = "IHO - Internal High-speed Oscillator"]
        pub const IHO: Self = Self::new(4);

        #[doc = "ALTHF1 - Alternate High-Frequency clock input (product-specific clock)"]
        pub const ALTHF_1: Self = Self::new(5);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CsvLfRefSel_SPEC;
impl crate::sealed::RegSpec for CsvLfRefSel_SPEC {
    type DataType = u32;
}

#[doc = "Select CSV Reference clock for LF clock"]
pub type CsvLfRefSel = crate::RegValueT<CsvLfRefSel_SPEC>;

impl CsvLfRefSel {
    #[doc = "Selects a source for clock clk_ref_lf.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.   It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time.  Same clcok sources are also souce for clk_lf.  Do not select the same clock."]
    #[inline(always)]
    pub fn lf_ref_mux(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        csv_lf_ref_sel::LfRefMux,
        csv_lf_ref_sel::LfRefMux,
        CsvLfRefSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            csv_lf_ref_sel::LfRefMux,
            csv_lf_ref_sel::LfRefMux,
            CsvLfRefSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CsvLfRefSel {
    #[inline(always)]
    fn default() -> CsvLfRefSel {
        <crate::RegValueT<CsvLfRefSel_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod csv_lf_ref_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct LfRefMux_SPEC;
    pub type LfRefMux = crate::EnumBitfieldStruct<u8, LfRefMux_SPEC>;
    impl LfRefMux {
        #[doc = "Precision internal low-speed oscillator, available in Active, DeepSleep, and Hibernate. (Product Specific)"]
        pub const PILO: Self = Self::new(0);

        #[doc = "Internal Low frequency Oscillator, available in Active, DeepSleep, and Hibernate.  (Product Specific)"]
        pub const ILO: Self = Self::new(1);

        #[doc = "Watch-crystal oscillator input, available in Active, DeepSleep, and Hibernate. (Product Specific)"]
        pub const WCO: Self = Self::new(2);

        #[doc = "Timer clock.  Divided clock from IHO set to 1MHz.  Available only during Active mode.  If this clock is selected as reference, CSV will be disabled by hardware when entering lower power modes (DPSLP) and re-enabled back in Active."]
        pub const TIMERCLK: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CsvPiloRefSel_SPEC;
impl crate::sealed::RegSpec for CsvPiloRefSel_SPEC {
    type DataType = u32;
}

#[doc = "Select CSV Reference clock for PILO clock"]
pub type CsvPiloRefSel = crate::RegValueT<CsvPiloRefSel_SPEC>;

impl CsvPiloRefSel {
    #[doc = "Selects a source for clock clk_ref_pilo.  Note that not all products support all clock sources.  Selecting a clock source that is not supported will result in undefined behavior.   It takes four cycles of the originally selected clock to switch away from it.  Do not disable the original clock during this time.  PILO is a source for clk_lf.  Do not select LF when LF clock is using PILO."]
    #[inline(always)]
    pub fn pilo_ref_mux(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        csv_pilo_ref_sel::PiloRefMux,
        csv_pilo_ref_sel::PiloRefMux,
        CsvPiloRefSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            csv_pilo_ref_sel::PiloRefMux,
            csv_pilo_ref_sel::PiloRefMux,
            CsvPiloRefSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CsvPiloRefSel {
    #[inline(always)]
    fn default() -> CsvPiloRefSel {
        <crate::RegValueT<CsvPiloRefSel_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod csv_pilo_ref_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PiloRefMux_SPEC;
    pub type PiloRefMux = crate::EnumBitfieldStruct<u8, PiloRefMux_SPEC>;
    impl PiloRefMux {
        #[doc = "Root of the low-speed clock tree (LFCLK)"]
        pub const LFCLK: Self = Self::new(0);

        #[doc = "Internal Low frequency Oscillator, available in Active, DeepSleep, and Hibernate.  (Product Specific)"]
        pub const ILO: Self = Self::new(1);

        #[doc = "Watch-crystal oscillator input, available in Active, DeepSleep, and Hibernate. (Product Specific)"]
        pub const WCO: Self = Self::new(2);

        #[doc = "Timer clock.  Divided clock from IHO set to 1MHz.  Available only during Active mode.  If this clock is selected as reference, CSV will be disabled by hardware when entering lower power modes (DPSLP) and re-enabled back in Active."]
        pub const TIMERCLK: Self = Self::new(3);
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
    #[doc = "A basic WatchDog Timer (WDT) reset has occurred since last power cycle.  ULP products: This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above).\n\nFor products that support high-voltage cause detection, this bit blocks recording of other high-voltage cause bits, except RESET_PORVDDD, or *XRES.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_wdt(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Fault logging system requested a reset from its Active logic.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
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

    #[doc = "Test controller or debugger asserted reset. This asserts low-voltage resets including the debug domain.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_tc_dbgreset(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU\\[0\\] requested a system reset through it\'s SYSRESETREQ.  This can be done via a debugger probe or in firmware.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_soft(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU\\[1\\] requested a system reset through it\'s SYSRESETREQ.  This can be done via a debugger probe or in firmware.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_soft1(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU\\[2\\] requested a system reset through it\'s SYSRESETREQ.  This can be done via a debugger probe or in firmware.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_soft2(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #0.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_mcwdt0(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #1.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_mcwdt1(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, ResCause_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Multi-Counter Watchdog timer reset #2.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_mcwdt2(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,ResCause_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Multi-Counter Watchdog timer reset #3.  This is a low-voltage cause bit that hardware clears when the low-voltage supply is initialized (see comments above)."]
    #[inline(always)]
    pub fn reset_mcwdt3(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, ResCause_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,ResCause_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Clock supervision logic requested a reset due to loss or frequency violation of a high-frequency clock.  Each bit index K corresponds to a HFCLK<K>.  Unimplemented clock bits return zero."]
    #[inline(always)]
    pub fn reset_csv_hf(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, ResCause2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,ResCause2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Clock supervision logic requested a reset due to loss or frequency violation of the reference clock source that is used to monitor the other HF clock sources."]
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
pub struct ResCauseExtend_SPEC;
impl crate::sealed::RegSpec for ResCauseExtend_SPEC {
    type DataType = u32;
}

#[doc = "Extended Reset Cause Observation Register"]
pub type ResCauseExtend = crate::RegValueT<ResCauseExtend_SPEC>;

impl ResCauseExtend {
    #[doc = "External XRES pin was asserted.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, or WDT.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_xres(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "External VDDD supply crossed brown-out limit.  Note that this cause will only be observable as long as the VDDD supply does not go below the POR (power on reset) detection limit.  Below this limit it is not possible to reliably retain information in the device.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, *XRES, or WDT.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_bodvddd(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Internal VCCD core supply crossed the brown-out limit.  Note that this detector will detect gross issues with the internal core supply, but may not catch all brown-out conditions.  Functional and timing supervision (CSV, WDT) is provided to create fully failsafe internal crash detection.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, *XRES, or WDT.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_bodvccd(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "External VBAT supply crossed brown-out limit.  Note that this cause will only be observable as long as the VDDD supply does not go below the POR (power on reset) detection limit.  Below this limit it is not possible to reliably retain information in the device.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, *XRES, or WDT.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_bodvbat(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Overvoltage detection on the internal core VCCD supply.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, *XRES, or WDT.  Hardware clears this bit during POR."]
    #[inline(always)]
    pub fn reset_ovdvccd(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "PXRES triggered.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, *XRES, or WDT.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
    #[inline(always)]
    pub fn reset_pxres(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ResCauseExtend_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,ResCauseExtend_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Structural reset was asserted.  This is a high-voltage cause bit that blocks recording of other high-voltage cause bits, except RESET_PORVDDD, *XRES, or WDT.  Hardware clears this bit during POR.  This bit is not blocked by other HV cause bits."]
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
pub struct PwrCbuckCtl_SPEC;
impl crate::sealed::RegSpec for PwrCbuckCtl_SPEC {
    type DataType = u32;
}

#[doc = "Core Buck Control Register"]
pub type PwrCbuckCtl = crate::RegValueT<PwrCbuckCtl_SPEC>;

impl PwrCbuckCtl {
    #[doc = "Voltage output selection.  This register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.   The actual CBUCK voltage is the maximum of this setting and the settings for selected mode (see PWR_BUCK_CTL.MODE).  \nThese settings follow the formula (0.58+0.02*CBUCK_VSEL).  \n0: 0.58V, 1: 0.60V, 2: 0.62V, 3: 0.64V, 4: 0.66V, 5: 0.68V, 6: 0.70V, 7: 0.72V, 8: 0.74V, 9: 0.76V, 10: 0.78V, 11: 0.80V, 12: 0.82V, 13: 0.84V, 14: 0.86V, 15: 0.88V, 16: 0.90V, 17: 0.92V, 18: 0.94V, 19: 0.96V, 20: 0.98V, 21: 1.00V, 22: 1.02V, 23: 1.04V, 24: 1.06V, 25: 1.08V, 26: 1.10V, 27: 1.12V, 28: 1.14V, 29: 1.16V, 30: 1.18V, 31: 1.20V."]
    #[inline(always)]
    pub fn cbuck_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrCbuckCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrCbuckCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "CBUCK mode.  Low ripple (high power) modes are intended for analog that needs low ripple.  Low power mode is suitable for digital processing.\nThe CBUCK mode is defined as = {mode*_sr_mode, mode*_sr_hp_submode\\[1:0\\], mode*_sr_lp_submode\\[1:0\\]}\nThe actual CBUCK mode is the maximum of this setting and the settings of all enabled step-down regulators.\n0x11: HP,Hysteretic PFM, High-Low (default Active)\n0x01: LP,Hysteretic PFM, High-Low  (default DeepSleep)"]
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
        <crate::RegValueT<PwrCbuckCtl_SPEC> as RegisterValue<_>>::new(267)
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
    #[doc = "Selects between CBUCK mode profiles.  \nWhen CBUCK_USE_SETTING=1, PWR_CBUCK_CTL settings are included in the harmonization and the maximum of the respective mode is used.\n\n00: Mode0: VSEL=0.8V; MODE= HP,Hysteretic PFM, High-Low (17)\n01: Mode1: VSEL=0.7V; MODE=17\n10: Mode2: VSEL=0.9V; MODE=17\n11: Forces the CBUCK to use the settings in PWR_CBUCK_CTL register, ignoring the other hardware requests.  This can be used as part of a firmware algorithm to change the voltage of an regulator.  This bit is cleared by any reset\\]."]
    #[inline(always)]
    pub fn cbuck_profile(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, PwrCbuckCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,PwrCbuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_ctl2(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PwrCbuckCtl2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PwrCbuckCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_ctl(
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
pub struct PwrCbuckDpslpCtl_SPEC;
impl crate::sealed::RegSpec for PwrCbuckDpslpCtl_SPEC {
    type DataType = u32;
}

#[doc = "Core Buck Deepsleep Control Register"]
pub type PwrCbuckDpslpCtl = crate::RegValueT<PwrCbuckDpslpCtl_SPEC>;

impl PwrCbuckDpslpCtl {
    #[doc = "Voltage output selection for DEEPSLEEP.  CBUCK_DPSLP_OVERRIDE=1 will casue these settings to be used during DEEPSLEEP mode. \nThis register is only reset by XRES, HIBERNATE wakeup, or supply supervision reset.   \nThese settings follow the formula (0.58+0.02*CBUCK_VSEL).  \n0: 0.58V, 1: 0.60V, 2: 0.62V, 3: 0.64V, 4: 0.66V, 5: 0.68V, 6: 0.70V, 7: 0.72V, 8: 0.74V, 9: 0.76V, 10: 0.78V, 11: 0.80V, 12: 0.82V, 13: 0.84V, 14: 0.86V, 15: 0.88V, 16: 0.90V, 17: 0.92V, 18: 0.94V, 19: 0.96V, 20: 0.98V, 21: 1.00V, 22: 1.02V, 23: 1.04V, 24: 1.06V, 25: 1.08V, 26: 1.10V, 27: 1.12V, 28: 1.14V, 29: 1.16V, 30: 1.18V, 31: 1.20V."]
    #[inline(always)]
    pub fn cbuck_dpslp_vsel(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrCbuckDpslpCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x1f,
            1,
            0,
            u8,
            u8,
            PwrCbuckDpslpCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "CBUCK mode.  Low ripple (high power) modes are intended for analog that needs low ripple.  Low power mode is suitable for digital processing.\nThe CBUCK mode is defined as = {mode*_sr_mode, mode*_sr_hp_submode\\[1:0\\], mode*_sr_lp_submode\\[1:0\\]}\n CBUCK_DPSLP_OVERRIDE=1 will casue these settings to be used during DEEPSLEEP mode. \n0x11: HP,Hysteretic PFM, High-Low (default Active)\n0x01: LP,Hysteretic PFM, High-Low  (default DeepSleep)"]
    #[inline(always)]
    pub fn cbuck_dpslp_mode(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrCbuckDpslpCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            8,
            0x1f,
            1,
            0,
            u8,
            u8,
            PwrCbuckDpslpCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Causes the settings in CBUCK_DPSLP_VSEL and CBUCK_DPSLP_MODE in this register to be used during DEEPSLEEP.  Can be used to override the normal hardware voltage behavior of 0.7V and LP, LP,Hysteretic PFM, High-Low  (default DeepSleep)"]
    #[inline(always)]
    pub fn cbuck_dpslp_override(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PwrCbuckDpslpCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PwrCbuckDpslpCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrCbuckDpslpCtl {
    #[inline(always)]
    fn default() -> PwrCbuckDpslpCtl {
        <crate::RegValueT<PwrCbuckDpslpCtl_SPEC> as RegisterValue<_>>::new(267)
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
    #[doc = "Indicates the SRAMLDO is finished with a transition.\n0: SRAMLDO busy\n1: SRAMLDO done"]
    #[inline(always)]
    pub fn sramldo_done(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrCbuckStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,PwrCbuckStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the state of the SRAMLDO bypass switch\n0: SRAMLDO enabled\n1: SRAMLDO bypassed"]
    #[inline(always)]
    pub fn sramldo_sw_on(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, PwrCbuckStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,PwrCbuckStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the RETLDO is finished with a transition.\n0: RETLDO busy\n1: RETLDO done"]
    #[inline(always)]
    pub fn retldo_done(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, PwrCbuckStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,PwrCbuckStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the MISCLDO is finished with a transition.\n0: MISCLDO busy\n1: MISCLDO done"]
    #[inline(always)]
    pub fn miscldo_done(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, PwrCbuckStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,PwrCbuckStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates the switching regulator current operating mode"]
    #[inline(always)]
    pub fn sr_cur_mode(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, PwrCbuckStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,PwrCbuckStatus_SPEC,crate::common::R>::from_register(self,0)
    }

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
pub struct PwrRetldoCtl_SPEC;
impl crate::sealed::RegSpec for PwrRetldoCtl_SPEC {
    type DataType = u32;
}

#[doc = "RETLDO Control Register"]
pub type PwrRetldoCtl = crate::RegValueT<PwrRetldoCtl_SPEC>;

impl PwrRetldoCtl {
    #[doc = "RETLDO output voltage during DEEPSLEEP modes\n\n \tretldo_gain=0\t\tretldo_gain=1\t\nretref_lvl\tTemp \tTemp 25C-125C\tTemp \tTemp 25C-125C\n<4:0>\t-40C\t\t-40C\n00000\t0.6150\t0.550\t0.7595\t0.679\n00001\t0.6262\t0.560\t0.7733\t0.691\n00010\t0.6374\t0.570\t0.7871\t0.704\n00011\t0.6485\t0.580\t0.8010\t0.716\n00100\t0.6597\t0.590\t0.8148\t0.728\n00101\t0.6709\t0.600\t0.8286\t0.741\n00110\t0.6821\t0.610\t0.8424\t0.753\n00111\t0.6933\t0.620\t0.8562\t0.765\n01000\t0.7045\t0.630\t0.8700\t0.778\n01001\t0.7045\t0.630\t0.8700\t0.778\n01010\t0.7045\t0.630\t0.8700\t0.778\n01011\t0.7045\t0.630\t0.8700\t0.778\n01100\t0.7045\t0.630\t0.8700\t0.778\n01101\t0.7045\t0.630\t0.8700\t0.778\n01110\t0.7045\t0.630\t0.8700\t0.778\n01111\t0.7045\t0.630\t0.8700\t0.778\n10000\t0.4361\t0.390\t0.5386\t0.481\n10001\t0.4473\t0.400\t0.5524\t0.494\n10010\t0.4585\t0.410\t0.5662\t0.506\n10011\t0.4696\t0.420\t0.5800\t0.519\n10100\t0.4808\t0.430\t0.5938\t0.531\n10101\t0.4920\t0.440\t0.6076\t0.543\n10110\t0.5032\t0.450\t0.6214\t0.556\n10111\t0.5144\t0.460\t0.6352\t0.568\n11000\t0.5255\t0.470\t0.6490\t0.580\n11001\t0.5367\t0.480\t0.6629\t0.593\n11010\t0.5479\t0.490\t0.6767\t0.605\n11011\t0.5591\t0.500\t0.6905\t0.617\n11100\t0.5703\t0.510\t0.7043\t0.630\n11101\t0.5815\t0.520\t0.7181\t0.642\n11110\t0.5926\t0.530\t0.7319\t0.654\n11111\t0.6038\t0.540\t0.7457\t0.667"]
    #[inline(always)]
    pub fn retldo_lvl(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrRetldoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrRetldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "RETLDO Gain During Active mode\n0: 2.00\n1: 2.47"]
    #[inline(always)]
    pub fn retldo_gain(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, PwrRetldoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,PwrRetldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "RETLDO output voltage during DEEPSLEEP modes\n\n \tretldo_gain=0\t\tretldo_gain=1\t\nretref_lvl\tTemp \tTemp 25C-125C\tTemp \tTemp 25C-125C\n<4:0>\t-40C\t\t-40C\n00000\t0.6150\t0.550\t0.7595\t0.679\n00001\t0.6262\t0.560\t0.7733\t0.691\n00010\t0.6374\t0.570\t0.7871\t0.704\n00011\t0.6485\t0.580\t0.8010\t0.716\n00100\t0.6597\t0.590\t0.8148\t0.728\n00101\t0.6709\t0.600\t0.8286\t0.741\n00110\t0.6821\t0.610\t0.8424\t0.753\n00111\t0.6933\t0.620\t0.8562\t0.765\n01000\t0.7045\t0.630\t0.8700\t0.778\n01001\t0.7045\t0.630\t0.8700\t0.778\n01010\t0.7045\t0.630\t0.8700\t0.778\n01011\t0.7045\t0.630\t0.8700\t0.778\n01100\t0.7045\t0.630\t0.8700\t0.778\n01101\t0.7045\t0.630\t0.8700\t0.778\n01110\t0.7045\t0.630\t0.8700\t0.778\n01111\t0.7045\t0.630\t0.8700\t0.778\n10000\t0.4361\t0.390\t0.5386\t0.481\n10001\t0.4473\t0.400\t0.5524\t0.494\n10010\t0.4585\t0.410\t0.5662\t0.506\n10011\t0.4696\t0.420\t0.5800\t0.519\n10100\t0.4808\t0.430\t0.5938\t0.531\n10101\t0.4920\t0.440\t0.6076\t0.543\n10110\t0.5032\t0.450\t0.6214\t0.556\n10111\t0.5144\t0.460\t0.6352\t0.568\n11000\t0.5255\t0.470\t0.6490\t0.580\n11001\t0.5367\t0.480\t0.6629\t0.593\n11010\t0.5479\t0.490\t0.6767\t0.605\n11011\t0.5591\t0.500\t0.6905\t0.617\n11100\t0.5703\t0.510\t0.7043\t0.630\n11101\t0.5815\t0.520\t0.7181\t0.642\n11110\t0.5926\t0.530\t0.7319\t0.654\n11111\t0.6038\t0.540\t0.7457\t0.667"]
    #[inline(always)]
    pub fn retldo_lvl_dpslp(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, PwrRetldoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,PwrRetldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "RETLDO Gain  during Deepslp modes\n0: 2.00\n1: 2.47"]
    #[inline(always)]
    pub fn retldo_gain_dpslp(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, PwrRetldoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,PwrRetldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrRetldoCtl {
    #[inline(always)]
    fn default() -> PwrRetldoCtl {
        <crate::RegValueT<PwrRetldoCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrSramldoCtl_SPEC;
impl crate::sealed::RegSpec for PwrSramldoCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAMLDO Control Register"]
pub type PwrSramldoCtl = crate::RegValueT<PwrSramldoCtl_SPEC>;

impl PwrSramldoCtl {
    #[doc = "SRAM LDO enable\n 0: Disabled (switch VCCD->VCCSRAM enabled)\n 1: Enabled (switch VCCD->VCCSRAM disabled)"]
    #[inline(always)]
    pub fn sramldo_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrSramldoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,PwrSramldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable SRAMLDO during deepsleep modes for fast wakeup time versus power savings."]
    #[inline(always)]
    pub fn sramldo_dpslp_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, PwrSramldoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,PwrSramldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SRAMLDO output voltage\nSetting  Voltage(V)   Setting  Voltage(V)\n 00000   0.58          10000   0.90\n 00001   0.60          10001   0.92\n 00001   0.60          10001   0.92\n 00010   0.62          10010   0.94\n 00011   0.64          10011   0.96\n 00100   0.66          10100   0.98\n 00101   0.68          10101   1.00\n 00110   0.70          10110   1.02\n 00111   0.72          10111   1.04\n 01000   0.74          11000   1.06\n 01001   0.76          11001   1.08\n 01010   0.78          11010   1.10\n 01011   0.80          11011   1.12\n 01100   0.82          11100   1.14\n 01101   0.84          11101   1.16\n 01110   0.86          11110   1.18\n 01111   0.88          11111   1.20"]
    #[inline(always)]
    pub fn sramldo_vout(
        self,
    ) -> crate::common::RegisterField<2, 0x1f, 1, 0, u8, u8, PwrSramldoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x1f,1,0,u8,u8,PwrSramldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrSramldoCtl {
    #[inline(always)]
    fn default() -> PwrSramldoCtl {
        <crate::RegValueT<PwrSramldoCtl_SPEC> as RegisterValue<_>>::new(44)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrMiscldoCtl_SPEC;
impl crate::sealed::RegSpec for PwrMiscldoCtl_SPEC {
    type DataType = u32;
}

#[doc = "MISCLDO Control Register"]
pub type PwrMiscldoCtl = crate::RegValueT<PwrMiscldoCtl_SPEC>;

impl PwrMiscldoCtl {
    #[doc = "MISCLDO enable"]
    #[inline(always)]
    pub fn miscldo_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrMiscldoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,PwrMiscldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "MISCLDO voltage mode\n   0: MISCLDO output follows VCCACT_MISC\n   1: MISCLDO output follows miscldo_vout<4:0>"]
    #[inline(always)]
    pub fn miscldo_mode(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, PwrMiscldoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,PwrMiscldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "MISCLDO output voltage\nSetting  Voltage(V)   Setting  Voltage(V)\n 00000   0.58          10000   0.90\n 00001   0.60          10001   0.92\n 00010   0.62          10010   0.94\n 00011   0.64          10011   0.96\n 00100   0.66          10100   0.98\n 00101   0.68          10101   1.00\n 00110   0.70          10110   1.02\n 00111   0.72          10111   1.04\n 01000   0.74          11000   1.06\n 01001   0.76          11001   1.08\n 01010   0.78          11010   1.10\n 01011   0.80          11011   1.12\n 01100   0.82          11100   1.14\n 01101   0.84          11101   1.16\n 01110   0.86          11110   1.18\n 01111   0.88          11111   1.20"]
    #[inline(always)]
    pub fn miscldo_vout(
        self,
    ) -> crate::common::RegisterField<2, 0x1f, 1, 0, u8, u8, PwrMiscldoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x1f,1,0,u8,u8,PwrMiscldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "MISCLDO VCCACT_MISC trim adjustment.  Proportional to VCCACT_MISC, numbers below at 0.9V.\nSetting   Adj @0.9V\n  0111       35mV     \n  0110       30mV     \n  0101       25mV     \n  0100       20mV     \n  0011       15mV     \n  0010       10mV     \n  0001        5mV     \n  0000        0mV     \n  1111       -5mV     \n  1110      -10mV     \n  1110      -10mV     \n  1101      -15mV     \n  1100      -20mV     \n  1011      -25mV     \n  1010      -30mV     \n  1001      -35mV     \n  1000      -40mV"]
    #[inline(always)]
    pub fn miscldo_vccact_trim(
        self,
    ) -> crate::common::RegisterField<7, 0xf, 1, 0, u8, u8, PwrMiscldoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<7,0xf,1,0,u8,u8,PwrMiscldoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrMiscldoCtl {
    #[inline(always)]
    fn default() -> PwrMiscldoCtl {
        <crate::RegValueT<PwrMiscldoCtl_SPEC> as RegisterValue<_>>::new(64)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrTrimPmuCtl0_SPEC;
impl crate::sealed::RegSpec for PwrTrimPmuCtl0_SPEC {
    type DataType = u32;
}

#[doc = "PMU Trim Register 0"]
pub type PwrTrimPmuCtl0 = crate::RegValueT<PwrTrimPmuCtl0_SPEC>;

impl PwrTrimPmuCtl0 {
    #[doc = "LP buffer voltage trim, 2\'s compliment format\nSetting  Vref(V)          Setting  Vref(V)\n 00000   0.600             10000   0.520 (-13.3 percent)\n 00001   0.605 (+0.83 percent)    10001   0.525 (-12.5 percent)\n 00010   0.610 (+1.67 percent)    10010   0.530 (-11.7 percent)\n 00011   0.615 (+2.50 percent)    10011   0.535 (-10.8 percent)\n 00100   0.620 (+3.33 percent)    10100   0.540 (-10.0 percent)\n 00101   0.625 (+4.17 percent)    10101   0.545 (-9.17 percent)\n 00110   0.630 (+5.00 percent)    10110   0.550 (-8.33 percent)\n 00111   0.635 (+5.83 percent)    10111   0.555 (-7.50 percent)\n 01000   0.640 (+6.67 percent)    11000   0.560 (-6.67 percent)\n 01001   0.645 (+7.50 percent)    11001   0.565 (-5.83 percent)\n 01010   0.650 (+8.33 percent)    11010   0.570 (-5.00 percent)\n 01011   0.655 (+9.17 percent)    11011   0.575 (-4.17 percent)\n 01100   0.660 (+10.0 percent)    11100   0.580 (-3.33 percent)\n 01101   0.665 (+10.8 percent)    11101   0.585 (-2.50 percent)\n 01110   0.670 (+11.7 percent)    11110   0.590 (-1.67 percent)\n 01111   0.675 (+12.5 percent)    11111   0.595 (-0.83 percent)"]
    #[inline(always)]
    pub fn lp_buf_trim(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, PwrTrimPmuCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "HPBG disable chop"]
    #[inline(always)]
    pub fn hpbg_dis_chop(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "HPBG chopping delay\nSetting  Delay\n   00    16us\n   01    32us\n   10    64us\n   11    128us"]
    #[inline(always)]
    pub fn hpbg_chop_delay(
        self,
    ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, PwrTrimPmuCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<6,0x3,1,0,u8,u8,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "High power bandgap reference voltage trim\nSetting   VOUT @1.16V  VOUT  percent \n  0111       41mV       +3.4 percent\n  0110       35mV       +2.9 percent\n  0101       29mV       +2.4 percent\n  0100       23mV       +1.9 percent\n  0011       18mV       +1.5 percent\n  0010       12mV       +1.0 percent\n  0001        6mV       +0.5 percent\n  0000        0mV        0.0 percent\n  1111       -5mV       -0.4 percent\n  1110      -11mV       -1.0 percent\n  1101      -16mV       -1.4 percent\n  1100      -22mV       -1.9 percent\n  1011      -27mV       -2.4 percent\n  1010      -32mV       -2.8 percent\n  1001      -38mV       -3.4 percent\n  1000      -43mV       -3.9 percent"]
    #[inline(always)]
    pub fn hpbg_trim(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, PwrTrimPmuCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "High power bandgap adjust for 0TC (TTTT,50C)"]
    #[inline(always)]
    pub fn hpbg_rctat_adj(
        self,
    ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, PwrTrimPmuCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<12,0xf,1,0,u8,u8,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "8MHz oscillator enable - use for Calibration\n   0:     Auto (powerup when used) \n   1:     Enabled (8MHz always on)"]
    #[inline(always)]
    pub fn osc8m_force_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "3.2/4MHz (PWM) oscillator enable - use for Calibration\n   0:     Auto (powerup when used) \n   1:     Enabled (3.2/4MHz always on)"]
    #[inline(always)]
    pub fn osc4m_force_en(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "PWM oscillator frequency select\n   0:      4.0MHz\n   1 :     3.2MHz"]
    #[inline(always)]
    pub fn osc4m_freq_sel(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Select oscillator to calibrate\n   0:       8MHz\n   1:     3.2M/4MHz"]
    #[inline(always)]
    pub fn osc_cal_freq_sel(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reset osc cal codes and cal_done signal"]
    #[inline(always)]
    pub fn osc_cal_reset(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Start oscillator calibration"]
    #[inline(always)]
    pub fn osc_cal_start(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Set to use manual cal code for 8MHz oscillator\n   0      Use calibration result\n   1      Use osc_cal_code_8M<4:0>"]
    #[inline(always)]
    pub fn osc_cal_manual_8m(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Set to use manual cal code for 3.2/4MHz oscillator\n   0      Use calibration result\n   1      Use osc_cal_code_4M<4:0>"]
    #[inline(always)]
    pub fn osc_cal_manual_4m(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, PwrTrimPmuCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Manual trim code to apply to 8MHz oscillator.  Only used if osc_cal_manual_8M=1."]
    #[inline(always)]
    pub fn osc_cal_code_8m(
        self,
    ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, PwrTrimPmuCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x1f,1,0,u8,u8,PwrTrimPmuCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrTrimPmuCtl0 {
    #[inline(always)]
    fn default() -> PwrTrimPmuCtl0 {
        <crate::RegValueT<PwrTrimPmuCtl0_SPEC> as RegisterValue<_>>::new(262144)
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
    #[doc = "Current boost enable input pin"]
    #[inline(always)]
    pub fn eco_ctrl_iboosten(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkTrimEcoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Amplitude trim"]
    #[inline(always)]
    pub fn eco_ctrl_cpboost(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, ClkTrimEcoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Watchdog trim"]
    #[inline(always)]
    pub fn eco_ctrl_wdboost(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ClkTrimEcoCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Feedback resistance trim"]
    #[inline(always)]
    pub fn eco_trim_fbk(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, ClkTrimEcoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Watchdog hysteresis trim"]
    #[inline(always)]
    pub fn eco_trim_wdhyst(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, ClkTrimEcoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Current bias trim input pin"]
    #[inline(always)]
    pub fn eco_trim_iref(
        self,
    ) -> crate::common::RegisterField<20, 0x1f, 1, 0, u8, u8, ClkTrimEcoCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0x1f,1,0,u8,u8,ClkTrimEcoCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ClkTrimEcoCtl {
    #[inline(always)]
    fn default() -> ClkTrimEcoCtl {
        <crate::RegValueT<ClkTrimEcoCtl_SPEC> as RegisterValue<_>>::new(8388608)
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
        <crate::RegValueT<WdtCtl_SPEC> as RegisterValue<_>>::new(3221225489)
    }
}
pub mod wdt_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct WdtClkSel_SPEC;
    pub type WdtClkSel = crate::EnumBitfieldStruct<u8, WdtClkSel_SPEC>;
    impl WdtClkSel {
        #[doc = "ILO - Internal Low-speed Oscillator, if present.\nWith this option selected, ILO reset is suppressed in Hibernate mode."]
        pub const ILO: Self = Self::new(0);

        #[doc = "PILO - Precision ILO. If present.\nWith this option selected, PILO reset is suppressed in Hibernate mode."]
        pub const PILO: Self = Self::new(1);

        #[doc = "RTC - Selected clk_rtc source, if present.  This choice is not recommended for applications that rely upon the watchdog timer for safety or security, unless the product supports clock supervision of clk_rtc (CSV_RTC).  Generation of clk_rtc is not protected by WDT_LOCK and is in a different memory region with potentially different security attributes."]
        pub const RTC: Self = Self::new(2);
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
    #[doc = "Current value of WDT Counter.  The write feature of this register is for verification purpose, have no synchronization, and can only be applied when the WDT is fully off.  When writing, the value is updated immediately in the WDT counter, but it will read back as the old value until this register resynchronizes just after the negedge of selected WDT clock.  Writes will be ignored if they occur when the WDT is enabled."]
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
    #[doc = "The number of bits to be considered for matching starting from LSb of the register.  Bit indices above this setting are NOT checked against MATCH.  This value provides control over the time-to-reset of the watchdog (which happens after 3 successive matches).  The four LSBs cannot be ignored for matching.  Settings <3 behave like a setting of 3.  If the setting is higher than the number of bits in the WDT counter, all actual bits in the counter are matched."]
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

#[doc = "ECO Configuration"]
#[non_exhaustive]
pub struct _ClkEco;

#[doc = "ECO Configuration"]
pub type ClkEco = &'static _ClkEco;

unsafe impl ::core::marker::Sync for _ClkEco {}
impl _ClkEco {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "ECO Configuration Register"]
    #[inline(always)]
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<clk_eco::Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_eco::Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "ECO Configuration Register 2"]
    #[inline(always)]
    pub const fn config2(
        &self,
    ) -> &'static crate::common::Reg<clk_eco::Config2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_eco::Config2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "ECO Status Register"]
    #[inline(always)]
    pub const fn status(
        &self,
    ) -> &'static crate::common::Reg<clk_eco::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<clk_eco::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }
}

unsafe impl AsPtr for _ClkEco {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod clk_eco {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "ECO Configuration Register"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "ECO prescaler disable command (mutually exclusive with ECO_DIV_ENABLE). SW sets this field to \'1\' and HW sets this field to \'0\'.\n \nHW sets ECO_DIV_DISABLE field to \'0\' immediately and HW sets CLK_ECO_PRESCALE.ECO_DIV_EN field to \'0\' immediately."]
        #[inline(always)]
        pub fn eco_div_disable(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ECO prescaler enable command (mutually exclusive with ECO_DIV_DISABLE). ECO Prescaler only works in ACTIVE and SLEEP modes.  SW sets this field to \'1\' to enable the divider and HW sets this field to \'0\' to indicate that divider enabling has completed. When the divider is enabled, its integer and fractional counters are initialized to \'0\'. If a divider is to be re-enabled using different integer and fractional divider values, the SW should follow these steps:\n0: Disable the divider using the ECO_DIV_DISABLE field.\n1: Configure CLK_ECO_PRESCALE registers.\n2: Enable the divider using the ECO_DIV_ENABLE field.\n \nHW sets the ECO_DIV_ENABLE field to \'0\' when the enabling is performed and HW set CLK_ECO_PRESCALER.ENABLED to \'1\' when the enabling is performed."]
        #[inline(always)]
        pub fn eco_div_enable(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Master enable for ECO oscillator.  Configure the settings in CLK_ECO_CONFIG2 to work with the selected crystal, before enabling ECO."]
        #[inline(always)]
        pub fn eco_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config {
        #[inline(always)]
        fn default() -> Config {
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config2_SPEC;
    impl crate::sealed::RegSpec for Config2_SPEC {
        type DataType = u32;
    }

    #[doc = "ECO Configuration Register 2"]
    pub type Config2 = crate::RegValueT<Config2_SPEC>;

    impl Config2 {
        #[doc = "Crystal load cap configuration trim"]
        #[inline(always)]
        pub fn eco_trim_cl(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Config2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain trim"]
        #[inline(always)]
        pub fn eco_trim_gain(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Config2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Amplifer detect enable"]
        #[inline(always)]
        pub fn eco_ctrl_ampdeten(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Config2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config2 {
        #[inline(always)]
        fn default() -> Config2 {
            <crate::RegValueT<Config2_SPEC> as RegisterValue<_>>::new(1563)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "ECO Status Register"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "Indicates the ECO internal oscillator circuit has sufficient amplitude.  It may not meet the PPM accuracy or duty cycle spec."]
        #[inline(always)]
        pub fn eco_ok(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Indicates the ECO internal oscillator circuit power has had enough time to fully stabilize and the CLK_EN can be set.  The ECO_OK bit should be used to determine that the ECO is ready for use."]
        #[inline(always)]
        pub fn eco_ready(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
        }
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
    ) -> &'static crate::common::ClusterRegisterArray<crate::srss::csv_hf::_CsvHfCsv, 14, 0x10>
    {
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
            pub fn csv_startup(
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

            #[doc = "Enables clock supervision, both frequency and loss.    \nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.  \nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\n\nA CSV error detection is reported to the Fault structure, or instead it can generate a power reset."]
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
            pub fn csv_lower(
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
            pub fn csv_upper(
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
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens. \nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn csv_period(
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
            pub fn csv_startup(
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

            #[doc = "Enables clock supervision, both frequency and loss.    \nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.  \nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\n\nA CSV error detection is reported to the Fault structure, or instead it can generate a power reset."]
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
            pub fn csv_lower(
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
            pub fn csv_upper(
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
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens. \nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn csv_period(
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
            pub fn csv_startup(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RefCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,RefCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables clock supervision, both frequency and loss.    \nCSV in Active domain: Clock supervision is reset during DeepSleep and Hibernate modes.  When enabled it begins operating automatically after a DeepSleep wakeup, but it must be reconfigured after Hibernate wakeup.  \nCSV in DeepSleep domain: Clock supervision is reset during Hibernate mode.  It must be reconfigured after Hibernate wakeup.\nCSV in Backup domain: Clock supervision operates during Hibernate mode, can be configured to wake from Hibernate, and continues operating during reboot.\n\nA CSV error detection is reported to the Fault structure."]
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
            pub fn csv_lower(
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
            pub fn csv_upper(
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
            #[doc = "Period time.  Set the Period -1, in monitored clock cycles, before the next monitored clock event happens. \nPERIOD <=  (UPPER+1) / FREQ_RATIO -1, with FREQ_RATIO = (Reference frequency / Monitored frequency)\nIn case the clocks are asynchronous: PERIOD <=  UPPER / FREQ_RATIO -1\nAdditionally margin must be added for accuracy of both clocks."]
            #[inline(always)]
            pub fn csv_period(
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
        #[doc = "Control bits for feedback divider.  Set the divide value before enabling the PLL, and do not change it while PLL is enabled.\n0-15: illegal (undefined behavior)\n16: divide by 16\n...\n200: divide by 200\n>200: illegal (undefined behavior)"]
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

        #[doc = "dco_mode=\'0\' DCO freq 160-310MHz , \'1\' - DCO freq 310-480MHz"]
        #[inline(always)]
        pub fn pll_dco_mode(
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

        #[doc = "disable internal bias"]
        #[inline(always)]
        pub fn pll_cs_pb2_dis(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, Config4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This value is a number of PFD clocks in relation to the DCO count.  Can change the number of counts, set by p_div in integer mode, by the values of -1, +1, or +2.\n0: 0\n1: -1\n2: +1\n3: +2\n\nIn integer and SSCG mode, PLL_TG must be set to 0.\nIf in fractional mode, PLL_TG must be 0 if frac_ratio <= 0.5 (pll_frac <= 2^23), PLL_TG must be 2 if frac_ratio > 0.5 (pll_frac > 2^23)."]
        #[inline(always)]
        pub fn pll_tg(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn pll_sp(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Config4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config4 {
        #[inline(always)]
        fn default() -> Config4 {
            <crate::RegValueT<Config4_SPEC> as RegisterValue<_>>::new(15)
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
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path for INT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_int(
            self,
        ) -> crate::common::RegisterField<7, 0x3f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<7,0x3f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for INT operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_acc_int(
            self,
        ) -> crate::common::RegisterField<14, 0x3f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for INT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_acc_int(
            self,
        ) -> crate::common::RegisterField<21, 0x3f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<21,0x3f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Power Up Accleration Coefficient for INT operation"]
        #[inline(always)]
        pub fn pwrup_acc_int(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config5 {
        #[inline(always)]
        fn default() -> Config5 {
            <crate::RegValueT<Config5_SPEC> as RegisterValue<_>>::new(74043432)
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
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter proportional path for FRACT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_fract(
            self,
        ) -> crate::common::RegisterField<7, 0x3f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<7,0x3f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for FRACT operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_acc_fract(
            self,
        ) -> crate::common::RegisterField<14, 0x3f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for FRACT operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_acc_fract(
            self,
        ) -> crate::common::RegisterField<21, 0x3f, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<21,0x3f,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Power Up Accleration Coefficient for FRACT operation"]
        #[inline(always)]
        pub fn pwrup_acc_fract(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, Config6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,Config6_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config6 {
        #[inline(always)]
        fn default() -> Config6 {
            <crate::RegValueT<Config6_SPEC> as RegisterValue<_>>::new(59363884)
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
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter proportional path for SSCG operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_sscg(
            self,
        ) -> crate::common::RegisterField<7, 0x3f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<7,0x3f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for SSCG operation.  Gain coefficient is 2^KI, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn ki_acc_sscg(
            self,
        ) -> crate::common::RegisterField<14, 0x3f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gain of P/I loop filter integrator path during cold start for SSCG operation.  Gain coefficient is 2^KP, eg. 0=>1, 15=>32768."]
        #[inline(always)]
        pub fn kp_acc_sscg(
            self,
        ) -> crate::common::RegisterField<21, 0x3f, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<21,0x3f,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Power Up Accleration Coefficient for SSCG operation"]
        #[inline(always)]
        pub fn pwrup_acc_sscg(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, Config7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,Config7_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config7 {
        #[inline(always)]
        fn default() -> Config7 {
            <crate::RegValueT<Config7_SPEC> as RegisterValue<_>>::new(74042908)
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

#[doc = "DPLL HP Configuration Register"]
#[non_exhaustive]
pub struct _ClkDpllHp;

#[doc = "DPLL HP Configuration Register"]
pub type ClkDpllHp = &'static _ClkDpllHp;

unsafe impl ::core::marker::Sync for _ClkDpllHp {}
impl _ClkDpllHp {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "DPLL_HP Configuration Register"]
    #[inline(always)]
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "DPLL_HP Configuration Register 2"]
    #[inline(always)]
    pub const fn config2(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Config2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Config2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "DPLL_HP Configuration Register 3"]
    #[inline(always)]
    pub const fn config3(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Config3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Config3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "DPLL_HP Configuration Register 4"]
    #[inline(always)]
    pub const fn config4(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Config4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Config4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "DPLL_HP Configuration Register 5"]
    #[inline(always)]
    pub const fn config5(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Config5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Config5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "DPLL_HP Trigmod SSCG Register"]
    #[inline(always)]
    pub const fn trigmod(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Trigmod_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Trigmod_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "DPLL_HP Trigmod2 SSCG Register"]
    #[inline(always)]
    pub const fn trigmod2(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Trigmod2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Trigmod2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "DPLL_HP Status Register"]
    #[inline(always)]
    pub const fn status(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::Status_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::Status_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "DPLL_HP_User DUTYCAL Control Register"]
    #[inline(always)]
    pub const fn dutycal_ctrl(
        &self,
    ) -> &'static crate::common::Reg<clk_dpll_hp::DutycalCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<clk_dpll_hp::DutycalCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }
}

unsafe impl AsPtr for _ClkDpllHp {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod clk_dpll_hp {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Configuration Register"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "N-divider division factor (N =  ndiv_sel_i + 1 ) (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_freq_ndiv_int_sel(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Config_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "P-divider division factor (P =  pdiv_sel_i + 1 ) (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_freq_pdiv_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Config_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "K-divider division factor (K =  kdiv_sel_i + 1 )"]
        #[inline(always)]
        pub fn pll_freq_kdiv_sel(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Config_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,Config_SPEC,crate::common::RW>::from_register(self,0)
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

        #[doc = "Master enable for PLL.  Setup PLL for integer, fract or SCSG  at least one cycle before setting ENABLE=1.\n\n0: Block is disabled.  When the PLL disables, hardware controls the bypass mux as described in BYPASS_SEL, before disabling the PLL circuit.\n1: Block is enabled"]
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
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(4115)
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

    #[doc = "DPLL_HP Configuration Register 2"]
    pub type Config2 = crate::RegValueT<Config2_SPEC>;

    impl Config2 {
        #[doc = "N-divider division factor (N =  ndiv_sel_i + 1) (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_freq_ndiv_fract_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1fffff,
            1,
            0,
            u32,
            u32,
            Config2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1fffff,
                1,
                0,
                u32,
                u32,
                Config2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "selects the waiting time for Power Initialization sequence, based on the PLL running frequency  (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_freq_mode_sel(
            self,
        ) -> crate::common::RegisterField<21, 0x7, 1, 0, u8, u8, Config2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<21,0x7,1,0,u8,u8,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "control word for trimming the regulated voltage that is internally generated from the 1v8 supply (default value = \'10\') (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_ivr_trim(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Config2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,Config2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config2 {
        #[inline(always)]
        fn default() -> Config2 {
            <crate::RegValueT<Config2_SPEC> as RegisterValue<_>>::new(148897792)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config3_SPEC;
    impl crate::sealed::RegSpec for Config3_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Configuration Register 3"]
    pub type Config3 = crate::RegValueT<Config3_SPEC>;

    impl Config3 {
        #[doc = "Select retimed reference clock (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_clkr_sel(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Config3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Config3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DSM clock division select (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_fdsm_sel(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x1,
            1,
            0,
            config3::PllFdsmSel,
            config3::PllFdsmSel,
            Config3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x1,
                1,
                0,
                config3::PllFdsmSel,
                config3::PllFdsmSel,
                Config3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Config3 {
        #[inline(always)]
        fn default() -> Config3 {
            <crate::RegValueT<Config3_SPEC> as RegisterValue<_>>::new(1)
        }
    }
    pub mod config3 {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PllFdsmSel_SPEC;
        pub type PllFdsmSel = crate::EnumBitfieldStruct<u8, PllFdsmSel_SPEC>;
        impl PllFdsmSel {
            #[doc = "Divide output by 4"]
            pub const DIV_BY_4: Self = Self::new(0);

            #[doc = "Divide output by 2"]
            pub const DIV_BY_2: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config4_SPEC;
    impl crate::sealed::RegSpec for Config4_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Configuration Register 4"]
    pub type Config4 = crate::RegValueT<Config4_SPEC>;

    impl Config4 {
        #[doc = "Alpha value of the coarse filter (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_lf_lc_alpha(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Beta value of the coarse filter (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_lf_lc_beta(
            self,
        ) -> crate::common::RegisterField<5, 0x1f, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x1f,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PQDIFF threshold under which FINE Filtering gets enabled (Cannot be changed on the fly when the PLL is enabled)\nCONFIG.PLL_FREQ_NDIV_INT_SEL >= 20 -> PLL_FLOCK_EN_THRESH == 0x7;   \nCONFIG.PLL_FREQ_NDIV_INT_SEL < 20  -> PLL_FLOCK_EN_THRESH == 0x3;"]
        #[inline(always)]
        pub fn pll_flock_en_thresh(
            self,
        ) -> crate::common::RegisterField<11, 0x7, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<11,0x7,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Period over which flock_en_thresh must be met in order for FINE Filtering enabling. Supported  values: 0-8 (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_flock_waitper(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PQDIFF threshold under which DLL asserts Freq LOCK (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_flock_lk_thresh(
            self,
        ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x7,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Period over which flock_en_thresh must be met in order for Freq Locking. Supported  values: 0-8 (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_flock_lk_waitper(
            self,
        ) -> crate::common::RegisterField<23, 0xf, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<23,0xf,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Period over which PQDIFF is computed/observed. If 0 = use HW computed window. Supported values: 0-4 and 8 (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_flock_obswin(
            self,
        ) -> crate::common::RegisterField<27, 0xf, 1, 0, u8, u8, Config4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<27,0xf,1,0,u8,u8,Config4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config4 {
        #[inline(always)]
        fn default() -> Config4 {
            <crate::RegValueT<Config4_SPEC> as RegisterValue<_>>::new(41293996)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config5_SPEC;
    impl crate::sealed::RegSpec for Config5_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Configuration Register 5"]
    pub type Config5 = crate::RegValueT<Config5_SPEC>;

    impl Config5 {
        #[doc = "External alpha value (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_lf_alpha(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "External beta value (Cannot be changed on the fly when the PLL is enabled)\nFref/(pdiv_sel_i+1) >= 25MHz -> PLL_LF_BETA == 0x14\nFref/(pdiv_sel_i+1) < 25MHz -> PLL_LF_BETA == 0x10"]
        #[inline(always)]
        pub fn pll_lf_beta(
            self,
        ) -> crate::common::RegisterField<5, 0x1f, 1, 0, u8, u8, Config5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x1f,1,0,u8,u8,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "enable for external loop filter control (alpha and beta values) (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_lf_set_params(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Config5_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,Config5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FW should read pll_dutycal_dig_o only when pll_dutycal_ok is high to know the status of DUTY CAL circuit."]
        #[inline(always)]
        pub fn pll_dt_cal_dig(
            self,
        ) -> crate::common::RegisterField<16, 0x1fff, 1, 0, u16, u16, Config5_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x1fff,1,0,u16,u16,Config5_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config5 {
        #[inline(always)]
        fn default() -> Config5 {
            <crate::RegValueT<Config5_SPEC> as RegisterValue<_>>::new(4756)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trigmod_SPEC;
    impl crate::sealed::RegSpec for Trigmod_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Trigmod SSCG Register"]
    pub type Trigmod = crate::RegValueT<Trigmod_SPEC>;

    impl Trigmod {
        #[doc = "Triangular-Frequency Modulation: modulation frequency. See formula in the BROS (word file) (Can be changed when PLL is enabled but cannot be changed on the fly when pll_trimod_en_i=1)"]
        #[inline(always)]
        pub fn pll_trimod_freq(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Trigmod_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Trigmod_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Triangular-Frequency Modulation: modulation gradient. See formula in the BROS (word file) (Can be changed when PLL is enabled but cannot be changed on the fly when pll_trimod_en_i=1)"]
        #[inline(always)]
        pub fn pll_trimod_grd(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Trigmod_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                Trigmod_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Trigmod {
        #[inline(always)]
        fn default() -> Trigmod {
            <crate::RegValueT<Trigmod_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trigmod2_SPEC;
    impl crate::sealed::RegSpec for Trigmod2_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Trigmod2 SSCG Register"]
    pub type Trigmod2 = crate::RegValueT<Trigmod2_SPEC>;

    impl Trigmod2 {
        #[doc = "triangular frequency modulation: trimod_rate = mod_grad_i * 16/mod_freq_i (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_trimod_rate(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7ffff,
            1,
            0,
            u32,
            u32,
            Trigmod2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7ffff,
                1,
                0,
                u32,
                u32,
                Trigmod2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Triangular-Frequency Modulation enable"]
        #[inline(always)]
        pub fn pll_trimod_en(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, Trigmod2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,Trigmod2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Triangular-Frequency Modulation stop"]
        #[inline(always)]
        pub fn pll_trimod_stp(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Trigmod2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,Trigmod2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Trigmod2 {
        #[inline(always)]
        fn default() -> Trigmod2 {
            <crate::RegValueT<Trigmod2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP Status Register"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "PLL Lock Indicator"]
        #[inline(always)]
        pub fn locked(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit sets whenever the PLL Lock bit goes low, and stays set until cleared by firmware."]
        #[inline(always)]
        pub fn unlock_occurred(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Status_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Restart lock detector"]
        #[inline(always)]
        pub fn pll_lockdet_res(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Status_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,Status_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "acknowledgement for lock detection restart"]
        #[inline(always)]
        pub fn pll_lockdet_res_ack(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<20,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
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
    pub struct DutycalCtrl_SPEC;
    impl crate::sealed::RegSpec for DutycalCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "DPLL_HP_User DUTYCAL Control Register"]
    pub type DutycalCtrl = crate::RegValueT<DutycalCtrl_SPEC>;

    impl DutycalCtrl {
        #[doc = "dutycal: margins for the duty cycle calibration error (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_dutycal_delta(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, DutycalCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,DutycalCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Status of the duty calibration ratio ok"]
        #[inline(always)]
        pub fn pll_duty_cal_ratio_ok(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, DutycalCtrl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,DutycalCtrl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Status of the duty calibration  ok"]
        #[inline(always)]
        pub fn pll_duty_cal_ok(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, DutycalCtrl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,DutycalCtrl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "duty cycle target (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_dutycal_target(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x1fff,
            1,
            0,
            u16,
            u16,
            DutycalCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x1fff,
                1,
                0,
                u16,
                u16,
                DutycalCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "dutycal: enables ring oscillator for duty cycle digitization (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_dutycal_ctrl_rg_en(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, DutycalCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<29,1,0,DutycalCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "dutycal: enables duty cycle calibration (Cannot be changed on the fly when the PLL is enabled)"]
        #[inline(always)]
        pub fn pll_dutycal_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DutycalCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DutycalCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DutycalCtrl {
        #[inline(always)]
        fn default() -> DutycalCtrl {
            <crate::RegValueT<DutycalCtrl_SPEC> as RegisterValue<_>>::new(2147483648)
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
        #[doc = "Successive Approximation Register (SAR) configuration for cold lock, used when code write=0.  Ignored when SAR_DIS==1.\n0x1...0xB: Number of cycles until SAR stops.\nothers: illegal"]
        #[inline(always)]
        pub fn sar_cycle_stop_cold(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Successive Approximation Register (SAR) configuration for fast lock, used when code write=1.  Ignored when SAR_DIS==1.\n0x1...0xB: Number of cycles until SAR stops.\nothers: illegal"]
        #[inline(always)]
        pub fn sar_cycle_stop_fast(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Disable Successive Approximation Register during locking for cold lock, used when code write=0.\n0: Use SAR.\n1: Disable SAR."]
        #[inline(always)]
        pub fn sar_dis_cold(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Disable Successive Approximation Register during locking for fast lock, used when code write=1.\n0: Use SAR.\n1: Disable SAR."]
        #[inline(always)]
        pub fn sar_dis_fast(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SAR FSM enable. Always set to 1 for functional mode. This register was kept in the design (and moved to hidden trim register) to increase coverage on the hard IP, and could be removed once the hard IP input is removed."]
        #[inline(always)]
        pub fn pll_sar_fsm_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trim for PLL local regulator for DCO\n0 0.906V\n1 0.786V\n2 0.846V\n3 0.876V\n4 0.936V\n5 0.966V\n6: 0.995V\n7: 1.05V"]
        #[inline(always)]
        pub fn ldo_dco_trim(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00\': disable, \'01\' first order SigmaDelta enabled;\'10\' third order SigmaDelta enabled;\'11\' Sigma delta first order enable - with dco_clk/4"]
        #[inline(always)]
        pub fn pll_dco_sd_sel(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "pll ldo peripheri voltage trim\n0 0.906V\n1 0.786V\n2 0.846V\n3 0.876V\n4 0.936V\n5 0.966V\n6: 0.995V\n7: 1.05V"]
        #[inline(always)]
        pub fn ldo_peri_trim(
            self,
        ) -> crate::common::RegisterField<19, 0x7, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<19,0x7,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Order of the delta-sigma modulator used for fractional mode.\n00: 4th order\n01: 3rd order\n10: 2nd order\n11: 1st order"]
        #[inline(always)]
        pub fn pll_frac_order(
            self,
        ) -> crate::common::RegisterField<22, 0x3, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<22,0x3,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Manual isolation control for PLL .  This field is ignored when ENABLE_CNT==1.  When controlling manually, de-assert >= 3us after ENABLE=1.  Assertion can happen in cycle just before ENABLE=0.\n0: Isolate outputs\n1: Do not isolate outputs"]
        #[inline(always)]
        pub fn isolate_n(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, DpllLpCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Terminal count for the stabilization counter handles PLL_ISOLATE_N"]
        #[inline(always)]
        pub fn isolate_cnt(
            self,
        ) -> crate::common::RegisterField<25, 0x3f, 1, 0, u8, u8, DpllLpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<25,0x3f,1,0,u8,u8,DpllLpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable for the PLL hardware sequencer.\n0: Disables the hardware sequencer.  When disabling the PLL, first deselect it using .BYPASS_SEL=PLL_REF, wait at least six PLL clock cycles, and then disable it with .ENABLE=0.  Before entering DEEPSLEEP, firmware must switch to another clock source and disable the PLL.\n1: Enables the hardware sequencer.  The sequencer handles all PLL enable/disable transitions, including around DEEPSLEEP entry/exit."]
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
            <crate::RegValueT<DpllLpCtl_SPEC> as RegisterValue<_>>::new(2394948627)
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
        #[doc = "counter for phase accelerate cycles during PLL wakeup for INT and FRAC modes\nOptimal settings:\n4 --> 5 MHz: 127\n5-->6 MHz: 157\n6-->7 MHz: 187\n7-->8 MHz: 217\n8-->9 MHz: 255\n9-->10 MHz: 286"]
        #[inline(always)]
        pub fn phase_acc_cnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1ff,
            1,
            0,
            u16,
            u16,
            DpllLpCtl3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1ff,
                1,
                0,
                u16,
                u16,
                DpllLpCtl3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "counter for phase accelerate cycles during PLL wakeup SSCG mode\nOptimal settings:\n4 --> 5 MHz: 127\n5-->6 MHz: 157\n6-->7 MHz: 187\n7-->8 MHz: 217\n8-->9 MHz: 248\n9-->10 MHz: 279"]
        #[inline(always)]
        pub fn phase_acc_cnt_sscg(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x1ff,
            1,
            0,
            u16,
            u16,
            DpllLpCtl3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x1ff,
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

        #[doc = "Wait time from when static phase error is within the lock window until lock signal asserts, for cold lock, used when code write=0.\n0: Illegal\n1: 1 PFD clocks\n2: 2 PFD clocks\n...\n255: 255 PFD clocks\nOptimal settings\nf, MHz        Wait Time, clocks\n---------      ------------------------------------\n 4-->5           53\n 5-->6           73\n 6-->7           85\n 7-->8           91\n 8-->9           104\n 9-->10         117\n\nNotes:\nFor initial DPLL locking or when DPLL Fast Lock is disabled (PLL_DIS_FAST_LOCK=1), user must program DPLL_CTL4.LOCK_WAIT_RISE using appropriate value for \'Without Code Write\' for corresponding frequency range."]
        #[inline(always)]
        pub fn lock_wait_rise_cold(
            self,
        ) -> crate::common::RegisterField<4, 0xff, 1, 0, u8, u8, DpllLpCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xff,1,0,u8,u8,DpllLpCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Wait time from when static phase error is within the lock window until lock signal asserts, for fast lock, used when code write=1.\n0: Illegal\n1: 1 PFD clocks\n2: 2 PFD clocks\n...\n255: 255 PFD clocks\nOptimal settings\nf, MHz        Wait Time, clocks\n---------      ------------------------------------\n 4-->5                      16\n 5-->6                      17\n 6-->7                      16\n 7-->8                      13\n 8-->9                      17\n 9-->10                    21"]
        #[inline(always)]
        pub fn lock_wait_rise_fast(
            self,
        ) -> crate::common::RegisterField<20, 0xff, 1, 0, u8, u8, DpllLpCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xff,1,0,u8,u8,DpllLpCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DpllLpCtl4 {
        #[inline(always)]
        fn default() -> DpllLpCtl4 {
            <crate::RegValueT<DpllLpCtl4_SPEC> as RegisterValue<_>>::new(3145856)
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
            0x7ff,
            1,
            0,
            u16,
            u16,
            DpllLpTest4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7ff,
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
        ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, DpllLpTest4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0x3f,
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
        ) -> crate::common::RegisterField<23, 0x3f, 1, 0, u8, u8, DpllLpTest4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                23,
                0x3f,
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
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<ram_trim::TrimRamCtl_SPEC, crate::common::RW>,
        10,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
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
        #[doc = "Trim value for RAM Type 0"]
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

        #[doc = "Watchdog Counter Action on service before lower limit. The lower limit action for counter 1 is ignored if this counter is cascaded into counter 2 (WDT_CASCADE1_2 = 1)"]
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
