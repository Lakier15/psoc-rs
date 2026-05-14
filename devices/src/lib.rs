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

use std::{
    cell::LazyCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
    sync::Mutex,
};

mod die;

pub mod part;

pub use die::{DICE, VALID_FEATURES};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Feature(pub &'static str);

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum FeatureValue {
    Flag,
    Property(&'static str),
    Version(&'static str),
}

impl FeatureValue {
    pub fn contents(&self) -> Option<&'static str> {
        match self {
            FeatureValue::Flag => None,
            FeatureValue::Property(v) | FeatureValue::Version(v) => Some(v),
        }
    }
}

pub type FeatureDefinitions = BTreeMap<Feature, BTreeSet<FeatureValue>>;
pub struct DieDefinition {
    pub name: &'static str,
    pub extends: Option<&'static DieDefinition>,
    pub cores: Option<&'static [&'static str]>,
    pub features: &'static [(Feature, FeatureValue)],
}

impl DieDefinition {
    pub fn pin_connections(&self) -> &BTreeMap<PeripheralSignal, Vec<PeripheralConnection>> {
        &self.json_data().pin_connections
    }

    pub fn parts(&self) -> &BTreeMap<String, part::Part> {
        &self.json_data().parts
    }

    pub fn cores(&self) -> &[&'static str] {
        self.cores.unwrap_or_else(|| {
            self.extends
                .map(|d| d.cores())
                .unwrap_or_else(|| panic!("Die {} has no cores", self.name))
        })
    }

    fn json_data(&self) -> &DieData {
        static JSON_CACHE: Mutex<LazyCell<HashMap<&'static str, &'static DieData>>> =
            Mutex::new(LazyCell::new(|| HashMap::new()));
        let mut cache = JSON_CACHE.lock().unwrap();
        cache.entry(self.name).or_insert_with(|| {
            let path = Path::new(file!())
                .parent()
                .unwrap()
                .join(format!("../data/{}.json", self.name));
            let data: DieData = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            Box::leak(Box::new(data))
        })
    }
}

pub fn target_for_core(core: &str) -> &'static str {
    match core {
        "cm0" => "thumbv6m-none-eabi",
        "cm4" => "thumbv7em-none-eabihf",
        "cm33_s" | "cm33_ns" => "thumbv8m.main-none-eabihf",
        _ => panic!("invalid core name: {core}"),
    }
}

#[derive(Deserialize)]
struct DieData {
    parts: BTreeMap<String, part::Part>,

    #[serde(deserialize_with = "deserialize_pin_connections")]
    pin_connections: BTreeMap<PeripheralSignal, Vec<PeripheralConnection>>,
}

#[derive(Deserialize, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PeripheralSignal {
    pub peripheral: String,
    pub signal: String,
}

#[derive(Deserialize, Clone)]
pub struct PeripheralConnection {
    pub instance: u8,
    pub port: u8,
    pub pin: u8,
    pub port_sel_value: u8,
}

#[derive(Deserialize)]
struct PinConnection {
    #[serde(flatten)]
    signal: PeripheralSignal,
    #[serde(flatten)]
    connection: PeripheralConnection,
}

fn deserialize_pin_connections<'de, D>(
    deserializer: D,
) -> Result<BTreeMap<PeripheralSignal, Vec<PeripheralConnection>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let connections = Vec::<PinConnection>::deserialize(deserializer)?;
    let mut result: BTreeMap<PeripheralSignal, Vec<PeripheralConnection>> = BTreeMap::new();
    for connection in connections {
        result
            .entry(connection.signal)
            .or_default()
            .push(connection.connection);
    }
    Ok(result)
}

/// Chip feature definitions.
/// Syntax:
/// ```text
///   flag;                     // A Boolean feature, detectable using cfg(flag).
///   property["a", "b", "c"];  // A property, detectable using cfg(property = "a").
///   versioned("1", "2", "3"); // A versioned feature, detectable using cfg(ip) to check presence,
///                             //   or cfg(ip_version = "2") to check version.
/// ```
#[macro_export]
macro_rules! features {
    // Syntax: flag; | ip("list","of", "versions"); | property["list", "of", "values"]
    ($(
        $name:ident
        $(($($version:literal),*))?
        $([$($property:literal),*])?
        ;
    )*) => {&[$(
        (Feature(stringify!($name)), features!(@value(
            $(($($version),*))?
            $([$($property),*])?
        )))
    ),*]};

    // A boolean feature,
    (@value()) => { &[FeatureValue::Flag] };

    (@value(($($version:literal),*))) => {
        &[$(FeatureValue::Version($version)),*]
    };
    (@value([$($property:literal),*])) => {
        &[$(FeatureValue::Property($property)),*]
    };
}

/// Chip definitions.
#[macro_export]
macro_rules! die {
    (
        $name:ident $(($($cores:ident),*))? : $extends:ident {$(
            $feature:ident $(($version:literal))? $([$property:literal])?;
        )*}
    ) => {
        die! { @extends(Some(&$extends)) @cores($($($cores),*)?) $name { $($feature $(($version))? $([$property])?;)* }}
    };

    (
        $name:ident $(($($cores:ident),*))? {$(
            $feature:ident $(($version:literal))? $([$property:literal])?;
        )*}
    ) => {
        die! { @extends(None) @cores($($($cores),*)?) $name { $($feature $(($version))? $([$property])?;)* }}
    };

    (
        @extends($extends:expr)
        @cores($($cores:ident),*)
        $name:ident {$(
            $feature:ident $(($version:literal))? $([$property:literal])?;
        )*}
    ) => { DieDefinition {
        name: stringify!($name),
        cores: die!(@cores($($cores),*)),
        extends: $extends,
        features: &[$(
            die!(@feature($feature $(($version))? $([$property])?))
        ),*],
    }};

    (@feature($feature:ident)) => { (Feature(stringify!($feature)), FeatureValue::Flag) };
    (@feature($feature:ident($version:literal))) => { (Feature(stringify!($feature)), FeatureValue::Version($version)) };
    (@feature($feature:ident[$property:literal])) => { (Feature(stringify!($feature)), FeatureValue::Property($property)) };

    (@cores($($cores:ident),+)) => { Some(&[$(stringify!($cores)),*]) };
    (@cores()) => { None };
}

pub fn build_feature_versions(
    feature: &'static [(Feature, &'static [FeatureValue])],
) -> FeatureDefinitions {
    let mut result = BTreeMap::new();
    for (feature, versions) in feature {
        let mut v = BTreeSet::new();
        for version in *versions {
            assert!(v.insert(*version), "Duplicate {version:?} for {feature:?}");
        }
        assert!(
            result.insert(*feature, v).is_none(),
            "Duplicate {feature:?}"
        );
    }

    result
}

impl DieDefinition {
    pub fn features(&self, valid_features: &FeatureDefinitions) -> BTreeMap<Feature, FeatureValue> {
        let base = self
            .extends
            .map(|d| d.features(valid_features))
            .unwrap_or_default();
        let mut result = BTreeMap::new();
        for (feature, value) in self.features {
            let Some(valid_values) = valid_features.get(feature) else {
                panic!("Invalid {feature:?} in die definition {}", self.name)
            };
            assert!(
                valid_values.contains(value),
                "{value:?} is not valid for {feature:?}"
            );
            assert!(
                result.insert(*feature, *value).is_none(),
                "Duplicate feature {feature:?} in die definition {}",
                self.name
            );
        }
        for (feature, value) in base {
            // Child definitions override parents, without producing an error.
            result.entry(feature).or_insert(value);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let features = build_feature_versions(VALID_FEATURES);
        let mut seen_die_names = HashSet::with_capacity(DICE.len());
        for die in DICE {
            assert!(
                seen_die_names.insert(die.name.to_lowercase()),
                "Duplicate die name {}",
                die.name
            );
            _ = die.features(&features);
        }
    }
}
