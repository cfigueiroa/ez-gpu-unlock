//! The precondition checks a route can require, and their results.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Every precondition the engine knows how to evaluate. Routes pick which of
/// them apply, and how much each one weighs, in the route data file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckId {
    /// The GPU is in the upstream device table.
    DeviceKnown,
    /// The GPU generation is one the route supports.
    GenerationSupported,
    /// The upstream marks the device stable, not experimental.
    DeviceStable,
    /// The machine booted in UEFI mode.
    UefiBoot,
    /// Secure Boot is off.
    SecureBootOff,
    /// The OS volume is not encrypted (BitLocker off and fully decrypted).
    OsVolumeDecrypted,
    /// A separate EFI System Partition, big enough for the unlock, exists.
    SeparateEsp,
    /// No virtual display adapter that confuses the display inventory.
    NoVirtualDisplay,
    /// An upstream hardware profile matches this GPU, board and route.
    ProfileMatch,
    /// No removable drive carries an EFI boot file the PC could run by accident.
    NoStaleUnlockUsb,
    /// Not a laptop GPU that the platform may power off (which resets the unlock).
    LaptopPower,
}

impl CheckId {
    pub const ALL: [Self; 11] = [
        Self::DeviceKnown,
        Self::GenerationSupported,
        Self::DeviceStable,
        Self::UefiBoot,
        Self::SecureBootOff,
        Self::OsVolumeDecrypted,
        Self::SeparateEsp,
        Self::NoVirtualDisplay,
        Self::ProfileMatch,
        Self::NoStaleUnlockUsb,
        Self::LaptopPower,
    ];

    /// The snake_case name used in data files, JSON and message keys.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DeviceKnown => "device_known",
            Self::GenerationSupported => "generation_supported",
            Self::DeviceStable => "device_stable",
            Self::UefiBoot => "uefi_boot",
            Self::SecureBootOff => "secure_boot_off",
            Self::OsVolumeDecrypted => "os_volume_decrypted",
            Self::SeparateEsp => "separate_esp",
            Self::NoVirtualDisplay => "no_virtual_display",
            Self::ProfileMatch => "profile_match",
            Self::NoStaleUnlockUsb => "no_stale_unlock_usb",
            Self::LaptopPower => "laptop_power",
        }
    }
}

/// How much a failed check weighs for a route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Failure blocks the route.
    Blocking,
    /// Failure is shown but does not block.
    Warning,
    /// Failure means the upstream never assessed this exact setup.
    Assessment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Fail,
    /// Could not be measured (missing admin rights, missing tool, missing data).
    Unknown,
}

/// The result of one check. `args` fills the placeholders of its message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
    pub id: CheckId,
    pub severity: Severity,
    pub status: Status,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_str_matches_serde_name() {
        for id in CheckId::ALL {
            let json = serde_json::to_string(&id).unwrap();
            assert_eq!(json, format!("\"{}\"", id.as_str()));
        }
    }
}
