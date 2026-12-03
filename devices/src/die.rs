// Copyright (c) 2026, Infineon Technologies AG or an affiliate of Infineon Technologies AG.
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except
// in compliance with the License. You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software distributed under the
// License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either
// express or implied. See the License for the specific language governing permissions and
// limitations under the License.

use crate::{DieDefinition, Feature, FeatureValue, die, features};

pub const VALID_FEATURES: &[(Feature, &[FeatureValue])] = features! {
    mxs40ioss("v0", "v2", "v3", "v5");
    mxs40sioss("v0", "v1.0", "v1.3");
    mxs22ioss;
    gpio0; gpio1; gpio2; gpio3; gpio4; gpio5; gpio6; gpio7;
    gpio8; gpio9; gpio10; gpio11; gpio12; gpio13; gpio14; gpio15;
    gpio16; gpio17; gpio18; gpio19; gpio20; gpio21;

    mxs40srss("v1.0", "v1.3", "v2.0", "v3.2", "v3.3");
    mxs40ssrss("v1.0", "v1.2", "v1.3");
    mxs22srss;
    imo;
    clock_path_0; clock_path_1; clock_path_2; clock_path_3;
    clock_path_4;  clock_path_5;  clock_path_6;  clock_path_7;
    clock_path_8;  clock_path_9;  clock_path_10; clock_path_11;
    clock_path_12; clock_path_13; clock_path_14; clock_path_15;
    clock_hf_0;   clock_hf_1;  clock_hf_2;  clock_hf_3;
    clock_hf_4;   clock_hf_5;  clock_hf_6;  clock_hf_7;
    clock_hf_8;   clock_hf_9;  clock_hf_10; clock_hf_11;
    clock_hf_12;  clock_hf_13; clock_hf_14; clock_hf_15;
    mcwdt0; mcwdt1;

    clock_path_fll["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
    clock_path_pll0["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
    clock_path_pll1["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
    clock_path_dpll_lp0["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
    clock_path_dpll_lp1["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
    clock_path_dpll_hp0["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
    // MXS22: the path the CPU is parked on while the clock tree is reconfigured. It must not be a
    // DPLL path; the PDL uses the first path after the DPLLs (`CY_SRSS_NUM_PLL`).
    clock_path_failsafe["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];

    ramc1; ramc2;

    trustzone;
};

const PSOC_6: DieDefinition = die! { psoc_6 (cm0, cm4) {
    mxs40ioss("v0");
    mxs40srss("v1.0");
    imo;

    clock_path_0; clock_path_1; clock_path_2; clock_path_3;
    clock_path_4; clock_path_5;
    clock_hf_0; clock_hf_1; clock_hf_2; clock_hf_3;
    clock_hf_4; clock_hf_5;
    clock_path_fll["0"];
    mcwdt0; mcwdt1;
}};

// TODO: The CM55 core is not supported yet.
const PSOC_EDGE: DieDefinition = die! { psoc_edge (cm33_s, cm33_ns) {
    trustzone;
    mxs22ioss;
    mxs22srss;

    clock_path_0; clock_path_1; clock_path_2; clock_path_3;
    clock_path_4; clock_path_5;
    clock_hf_0; clock_hf_1; clock_hf_2; clock_hf_3;
    clock_hf_4; clock_hf_5; clock_hf_6; clock_hf_7;
    clock_hf_8; clock_hf_9; clock_hf_10; clock_hf_11;
    clock_hf_12; clock_hf_13;
    // SRSS_NUM_TOTAL_DPLL = 3 (DPLLs on paths 0-2), so path 3 is the first direct path.
    clock_path_failsafe["3"];
    // TODO: DPLL_LP0/LP1/HP0 sit on paths 0/1/2, but their MXS22 drivers are not written yet
    //       (LP-DPLL fields changed vs. MXS40SSRSS, HP-DPLL is new). Until then the paths have no
    //       multiplier:
    //       clock_path_dpll_lp0["0"]; clock_path_dpll_lp1["1"]; clock_path_dpll_hp0["2"];
    // SRSS has two MCWDT blocks, but the PAC only exposes an interrupt for MCWDT_0.
    mcwdt0;
}};

pub static DICE: &[DieDefinition] = &[
    die! { psc3 (cm33_s, cm33_ns) {
        trustzone;
        mxs40sioss("v1.0");
        gpio0; gpio1; gpio2; gpio3; gpio4; gpio5; gpio6; gpio7;
        gpio8; gpio9;

        mxs40ssrss("v1.2");
        imo;
        clock_path_0; clock_path_1; clock_path_2; clock_path_3;
        clock_path_4; clock_path_5;
        clock_hf_0; clock_hf_1; clock_hf_2; clock_hf_3;
        clock_hf_4; clock_hf_5; clock_hf_6;
        clock_path_fll["0"];
        clock_path_dpll_lp0["1"];
        clock_path_dpll_lp1["2"];
        mcwdt0;
    }},
    die! { psoc6_01 : PSOC_6 {
        gpio0; gpio1; gpio2; gpio3; gpio4; gpio5; gpio6; gpio7;
        gpio8; gpio9; gpio10; gpio11; gpio12; gpio13; gpio14;
    } },
    die! { psoc6_02 : PSOC_6 {
        gpio0; gpio1; gpio2; gpio3; gpio4; gpio5; gpio6; gpio7;
        gpio8; gpio9; gpio10; gpio11; gpio12; gpio13; gpio14;

        ramc1; ramc2;
    } },
    die! { psoc6_03 : PSOC_6 {
        gpio0; gpio2; gpio3; gpio5; gpio6; gpio7;
        gpio8; gpio9; gpio10; gpio11; gpio12; gpio14;
    } },
    die! { psoc6_04 : PSOC_6 {
        gpio0; gpio2; gpio3; gpio5; gpio6; gpio7;
        gpio8; gpio9; gpio10; gpio11; gpio12; gpio14;
    } },
    die! { pse8x4 : PSOC_EDGE {
        // Ports 1 and 4 are the SMIF0/SMIF1 data pads (external flash / PSRAM) on every E8x
        // package, powered from VDDIO_SMIF0/1. The device-db types them as AUX rather than GPIO
        // (their only HSIOM alternates are TCPWM lines), and they have no secure interrupt, only a
        // non-secure Active-domain one. They are left out of the GPIO driver; leaving them out also
        // keeps it away from the pins the CM33 executes from (XIP over SMIF0).
        gpio0; gpio2; gpio3; gpio5; gpio6; gpio7;
        gpio8; gpio9; gpio10; gpio11; gpio12; gpio13; gpio14; gpio15;
        gpio16; gpio17; gpio18; gpio19; gpio20; gpio21;
    } },
];
