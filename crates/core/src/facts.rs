//! What a probe measured on one machine. Plain data: serializable, so a user
//! can save it, share it in a compatibility report or replay it with
//! `doctor --from <file>`.

use serde::{Deserialize, Serialize};

use crate::pci::{PciId, PnpPci};

/// Current schema of [`Facts`]. Bump on any breaking change.
pub const FACTS_SCHEMA: u32 = 1;

/// A yes/no answer that may not be measurable (for example without admin).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tri {
    Yes,
    No,
    #[default]
    Unknown,
}

impl From<Option<bool>> for Tri {
    fn from(v: Option<bool>) -> Self {
        match v {
            Some(true) => Self::Yes,
            Some(false) => Self::No,
            None => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsKind {
    Windows,
    Linux,
    #[default]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Firmware {
    Uefi,
    Bios,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub manufacturer: String,
    pub product: String,
}

/// Any display adapter the OS lists. `pci` is `None` for virtual adapters
/// (remote desktop, streaming and indirect display drivers).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayAdapter {
    pub name: String,
    #[serde(default)]
    pub pci: Option<PnpPci>,
    #[serde(default)]
    pub driver: Option<String>,
}

/// One NVIDIA GPU.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gpu {
    pub name: String,
    pub id: PciId,
    #[serde(default)]
    pub subsys: Option<PciId>,
    #[serde(default)]
    pub revision: Option<u8>,
    #[serde(default)]
    pub bus_id: Option<String>,
    #[serde(default)]
    pub driver: Option<String>,
    #[serde(default)]
    pub vbios: Option<String>,
    /// BAR1 aperture in MiB; large values mean Resizable BAR is active.
    #[serde(default)]
    pub bar1_mib: Option<u64>,
}

/// An EFI System Partition. `is_system` marks the one the OS booted from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Esp {
    pub disk: u32,
    pub partition: u32,
    pub size_mib: u64,
    pub is_system: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LinuxFacts {
    pub kernel: String,
    /// Value of `gpu_unlock.targets=` on the kernel command line, if present.
    #[serde(default)]
    pub cmdline_targets: Option<String>,
    /// Whether the `gpu_unlock` kernel module is loaded right now.
    #[serde(default)]
    pub module_loaded: bool,
}

/// Everything `doctor` knows about the host. Fields a probe could not
/// measure stay at their `Unknown`/empty default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    pub schema: u32,
    pub os: OsKind,
    #[serde(default)]
    pub os_version: String,
    #[serde(default)]
    pub firmware: Firmware,
    #[serde(default)]
    pub admin: bool,
    #[serde(default)]
    pub secure_boot: Tri,
    /// Whether the OS volume is encrypted or protected (BitLocker on Windows).
    #[serde(default)]
    pub os_volume_encrypted: Tri,
    #[serde(default)]
    pub vbs_running: Tri,
    #[serde(default)]
    pub board: Option<Board>,
    #[serde(default)]
    pub bios_version: Option<String>,
    #[serde(default)]
    pub display_adapters: Vec<DisplayAdapter>,
    #[serde(default)]
    pub gpus: Vec<Gpu>,
    #[serde(default)]
    pub esps: Vec<Esp>,
    /// `\EFI\BOOT\BOOTX64.EFI` (or the Linux mount equivalent) found on
    /// removable drives. A PC set to boot from USB will run these.
    #[serde(default)]
    pub removable_efi_boot_files: Vec<String>,
    #[serde(default)]
    pub linux: Option<LinuxFacts>,
    /// Probe-side remarks, such as a tool that was missing.
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Facts {
    /// Empty facts for `os`, every measurement unknown.
    pub fn empty(os: OsKind) -> Self {
        Self {
            schema: FACTS_SCHEMA,
            os,
            os_version: String::new(),
            firmware: Firmware::Unknown,
            admin: false,
            secure_boot: Tri::Unknown,
            os_volume_encrypted: Tri::Unknown,
            vbs_running: Tri::Unknown,
            board: None,
            bios_version: None,
            display_adapters: Vec::new(),
            gpus: Vec::new(),
            esps: Vec::new(),
            removable_efi_boot_files: Vec::new(),
            linux: None,
            notes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_json_fills_defaults() {
        let f: Facts = serde_json::from_str(r#"{"schema":1,"os":"windows"}"#).unwrap();
        assert_eq!(f, Facts::empty(OsKind::Windows));
    }

    #[test]
    fn tri_from_option() {
        assert_eq!(Tri::from(Some(true)), Tri::Yes);
        assert_eq!(Tri::from(Some(false)), Tri::No);
        assert_eq!(Tri::from(None), Tri::Unknown);
    }
}
