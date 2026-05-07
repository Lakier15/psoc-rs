//! Definitions specific to a die (such as register definitions and routing of peripherals to pins).

macro_rules! die {
    ($name:ident) => {
        paste::paste! {
            #[cfg(die = "" [< $name >])]
            pub use [<psoc_pac_ $name>]::*;
        }
    };
}

die!(psc3);
die!(psoc6_01);
die!(psoc6_02);
die!(psoc6_03);
die!(psoc6_04);
