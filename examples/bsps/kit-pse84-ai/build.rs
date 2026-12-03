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

//! Provides this board's `board.x` (memory layout) to the linker. `psoc` must be built with the
//! `board-memory` feature, so that it doesn't provide its own: two board.x on the linker search
//! path would not be an error, the linker would silently use one of them. `links = "psoc-board"` in
//! Cargo.toml makes Cargo reject a second crate providing board.x.

use std::{env, fs, path::PathBuf};

fn main() {
    // Set by psoc's build script (`links = "psoc"`) when its `board-memory` feature is enabled.
    if env::var_os("DEP_PSOC_BOARD_MEMORY").is_none() {
        println!(
            "cargo::error=this board support crate provides board.x, so it must enable the \
             `board-memory` feature of its psoc dependency"
        );
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::copy("board.x", out_dir.join("board.x")).expect("failed to copy board.x to OUT_DIR");
    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rerun-if-changed=board.x");
}
