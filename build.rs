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

use std::env;
use std::fs;
use std::path::PathBuf;

macro_rules! error {
    ($($args:expr),*) => {{
        println!("cargo::error={}", format!($($args),*));
        std::process::exit(0);
    }};
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let parts = psoc_devices::DICE
        .iter()
        .flat_map(|die| die.parts().iter().map(move |p| (die, p)));

    let selected_part = parts
        .filter(|(_, (name, _))| {
            env::var(format!(
                "CARGO_FEATURE_DEVICE_{}",
                name.to_uppercase().replace('-', "_")
            ))
            .is_ok()
        })
        .collect::<Vec<_>>();

    let (die, (mpn, part)) = match selected_part.as_slice() {
        [part] => part,
        [] => error!("no device selected; you must enable exactly one device feature"),
        parts => error!(
            "multiple devices enabed: {}; \
                you must enable exactly one device feature",
            parts
                .iter()
                .map(|(_, (name, _))| name.to_lowercase())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };

    let selected_core = std::env::vars()
        .flat_map(|(k, _)| k.strip_prefix("CARGO_FEATURE_CORE_").map(str::to_lowercase))
        .next()
        .unwrap_or_else(|| die.cores().first().unwrap().to_string());

    println!("cargo:rustc-check-cfg=cfg(boot_image)");
    if std::env::var("CARGO_FEATURE_BOOT_IMAGE").is_ok() {
        let boot_image = match (die.name, selected_core.as_str()) {
            ("psoc6_01", "cm4") => "boot/psoc6_01_cm0p_sleep.bin",
            ("psoc6_02", "cm4") => "boot/psoc6_02_cm0p_sleep.bin",
            ("psoc6_03", "cm4") => "boot/psoc6_03_cm0p_sleep.bin",
            ("psoc6_04", "cm4") => "boot/psoc6_04_cm0p_sleep.bin",
            _ => {
                println!(
                    "cargo::error=No boot image available for device '{}' and core '{}'",
                    die.name, selected_core
                );
                std::process::exit(0);
            }
        };
        println!("cargo:rustc-cfg=boot_image");
        println!(
            "cargo:rustc-env=BOOT_IMAGE={}/{boot_image}",
            std::env::var("CARGO_MANIFEST_DIR").unwrap()
        );
    }

    // Generate Rust code for the selected part.
    let device_rs = part.generate_device_file(die);
    std::fs::write(out_dir.join("device.rs"), device_rs).expect("failed to write part.rs");

    let selected_memory_x = PathBuf::from("ld")
        .join(die.name)
        .join(format!("{}.x", mpn.to_lowercase()));
    println!("cargo:rerun-if-changed=ld/psoc.x");
    println!("cargo:rerun-if-changed={}", selected_memory_x.display());

    fs::copy("ld/psoc.x", out_dir.join("psoc.x")).expect("failed to copy linker script to OUT_DIR");
    fs::copy(&selected_memory_x, out_dir.join("memory.x"))
        .expect("failed to copy linker script to OUT_DIR");

    // With `board-memory`, a board support crate puts its own board.x on the linker search path.
    // Only one board.x may exist, so don't provide the default in that case. The board support
    // crate checks DEP_PSOC_BOARD_MEMORY (`links = "psoc"`) to make sure this feature is enabled.
    if std::env::var("CARGO_FEATURE_BOARD_MEMORY").is_ok() {
        println!("cargo::metadata=board_memory=1");
    } else {
        let part_memory_x =
            fs::read_to_string(&selected_memory_x).expect("failed to read the part's memory file");
        let board_x =
            if defines_region(&part_memory_x, "FLASH") && defines_region(&part_memory_x, "RAM") {
                "/* Default board.x: no board-specific memory layout. */\n".to_string()
            } else {
                // The part's file leaves FLASH and RAM to the board. Without a board support crate,
                // the link would fail with an unhelpful "memory region not defined: FLASH". Instead,
                // define placeholder regions so that linking reaches this ASSERT and fails with a clear
                // message. This only affects linking: `cargo check` without a board still works.
                format!(
                "/* Default board.x: {mpn} needs a board memory layout, but none was provided. */
MEMORY {{ PSOC_NO_BOARD_MEMORY : ORIGIN = 0, LENGTH = 0x80000000 }}
REGION_ALIAS(\"FLASH\", PSOC_NO_BOARD_MEMORY);
REGION_ALIAS(\"RAM\", PSOC_NO_BOARD_MEMORY);
ASSERT(0, \"
ERROR(psoc): {mpn} does not define the FLASH and RAM memory regions: where
the application lives depends on the board (e.g. external flash). Use a board support
crate that provides a board.x memory layout and enables the `board-memory` feature of
psoc (see ld/psoc.x and {}).\");
",
                selected_memory_x.display()
            )
            };
        fs::write(out_dir.join("board.x"), board_x).expect("failed to write board.x to OUT_DIR");
    }

    println!("cargo:rustc-link-search={}", out_dir.display());
}

/// Whether the linker script `script` defines the memory region `name`, either in a `MEMORY` block
/// (`NAME (attrs) : ORIGIN = ...`) or with `REGION_ALIAS("NAME", ...)`.
///
/// This is a heuristic, not a linker script parser: comments are stripped, and then any `NAME`
/// token directly followed by `:` or `(` (whitespace allowed), or `REGION_ALIAS("NAME"`, counts.
/// It is good enough for the part files in ld/, which only contain MEMORY blocks and assignments.
fn defines_region(script: &str, name: &str) -> bool {
    // Strip /* */ comments.
    let mut text = String::new();
    let mut rest = script;
    while let Some(start) = rest.find("/*") {
        text.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        rest = after.find("*/").map_or("", |end| &after[end + 2..]);
    }
    text.push_str(rest);

    let no_whitespace: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if no_whitespace.contains(&format!("REGION_ALIAS(\"{name}\"")) {
        return true;
    }
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(i, _)| {
        !text[..i].ends_with(is_ident)
            && text[i + name.len()..].trim_start().starts_with([':', '('])
    })
}
