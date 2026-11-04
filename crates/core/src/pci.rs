//! PCI identifiers and the parsers for the forms Windows and NVIDIA tools print.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// PCI vendor id of NVIDIA.
pub const NVIDIA_VENDOR: u16 = 0x10de;

/// A PCI `vendor:device` pair, printed and parsed as `10de:2203`.
///
/// Also used for subsystem ids, where `vendor` is the subsystem vendor (the
/// board maker) and `device` the subsystem device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PciId {
    pub vendor: u16,
    pub device: u16,
}

/// A string that is not a PCI id in any accepted form.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid PCI id `{0}`")]
pub struct PciParseError(pub String);

impl PciId {
    pub const fn new(vendor: u16, device: u16) -> Self {
        Self { vendor, device }
    }

    pub const fn is_nvidia(self) -> bool {
        self.vendor == NVIDIA_VENDOR
    }

    /// Parses the packed form NVML and `nvidia-smi` print, `0xDDDDVVVV`:
    /// device (or subsystem device) in the high half, vendor in the low half.
    pub fn from_packed(s: &str) -> Result<Self, PciParseError> {
        let hex = strip_0x(s.trim());
        if hex.len() != 8 {
            return Err(PciParseError(s.to_owned()));
        }
        let v = u32::from_str_radix(hex, 16).map_err(|_| PciParseError(s.to_owned()))?;
        let [d_hi, d_lo, v_hi, v_lo] = v.to_be_bytes();
        Ok(Self::new(
            u16::from_be_bytes([v_hi, v_lo]),
            u16::from_be_bytes([d_hi, d_lo]),
        ))
    }
}

fn strip_0x(s: &str) -> &str {
    s.strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s)
}

fn parse_hex16(s: &str) -> Option<u16> {
    let t = strip_0x(s.trim());
    if t.is_empty() || t.len() > 4 {
        return None;
    }
    u16::from_str_radix(t, 16).ok()
}

impl fmt::Display for PciId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04x}:{:04x}", self.vendor, self.device)
    }
}

impl FromStr for PciId {
    type Err = PciParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (v, d) = s
            .split_once(':')
            .ok_or_else(|| PciParseError(s.to_owned()))?;
        match (parse_hex16(v), parse_hex16(d)) {
            (Some(vendor), Some(device)) => Ok(Self::new(vendor, device)),
            _ => Err(PciParseError(s.to_owned())),
        }
    }
}

impl TryFrom<String> for PciId {
    type Error = PciParseError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<PciId> for String {
    fn from(id: PciId) -> Self {
        id.to_string()
    }
}

/// The PCI part of a Windows PnP instance id such as
/// `PCI\VEN_10DE&DEV_2203&SUBSYS_F2941569&REV_A1\4&...`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PnpPci {
    pub id: PciId,
    pub subsys: Option<PciId>,
    pub revision: Option<u8>,
}

/// Parses a Windows PnP instance id. Returns `None` for anything that is not a
/// PCI device, such as the virtual display adapters `ROOT\DISPLAY\0000`.
///
/// `SUBSYS_DDDDVVVV` carries the subsystem device first and the subsystem
/// vendor last, the reverse of how the pair is printed.
pub fn parse_pnp_pci(pnp: &str) -> Option<PnpPci> {
    let upper = pnp.trim().to_ascii_uppercase();
    let rest = upper.strip_prefix("PCI\\")?;
    let ids = rest.split('\\').next()?;
    let (mut ven, mut dev, mut subsys, mut rev) = (None, None, None, None);
    for part in ids.split('&') {
        if let Some(v) = part.strip_prefix("VEN_") {
            ven = parse_hex16(v);
        } else if let Some(v) = part.strip_prefix("DEV_") {
            dev = parse_hex16(v);
        } else if let Some(v) = part.strip_prefix("SUBSYS_") {
            subsys = parse_subsys(v);
        } else if let Some(v) = part.strip_prefix("REV_") {
            rev = u8::from_str_radix(v, 16).ok();
        }
    }
    Some(PnpPci {
        id: PciId::new(ven?, dev?),
        subsys,
        revision: rev,
    })
}

fn parse_subsys(v: &str) -> Option<PciId> {
    if v.len() != 8 || !v.is_ascii() {
        return None;
    }
    let (device, vendor) = v.split_at(4);
    Some(PciId::new(parse_hex16(vendor)?, parse_hex16(device)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints_canonical_form() {
        let id: PciId = "10DE:2203".parse().unwrap();
        assert_eq!(id, PciId::new(0x10de, 0x2203));
        assert_eq!(id.to_string(), "10de:2203");
        assert!(id.is_nvidia());
        assert!("10de".parse::<PciId>().is_err());
        assert!("10de:12345".parse::<PciId>().is_err());
        assert!("zz:2203".parse::<PciId>().is_err());
    }

    #[test]
    fn packed_form_puts_vendor_in_low_half() {
        assert_eq!(
            PciId::from_packed("0x220310DE").unwrap(),
            PciId::new(0x10de, 0x2203)
        );
        assert_eq!(
            PciId::from_packed("0xF2941569").unwrap(),
            PciId::new(0x1569, 0xf294)
        );
        assert!(PciId::from_packed("0x2203").is_err());
    }

    #[test]
    fn pnp_subsys_is_device_then_vendor() {
        let p =
            parse_pnp_pci(r"PCI\VEN_10DE&DEV_2203&SUBSYS_F2941569&REV_A1\4&1234&0&0008").unwrap();
        assert_eq!(p.id, PciId::new(0x10de, 0x2203));
        assert_eq!(p.subsys, Some(PciId::new(0x1569, 0xf294)));
        assert_eq!(p.revision, Some(0xa1));
    }

    #[test]
    fn virtual_adapters_are_not_pci() {
        assert_eq!(parse_pnp_pci(r"ROOT\DISPLAY\0000"), None);
        assert_eq!(parse_pnp_pci(r"SWD\REMOTEDISPLAYENUM\1"), None);
    }

    #[test]
    fn serde_round_trip_as_string() {
        let id = PciId::new(0x10de, 0x2204);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"10de:2204\"");
        assert_eq!(serde_json::from_str::<PciId>(&json).unwrap(), id);
        assert!(serde_json::from_str::<PciId>("\"nope\"").is_err());
    }
}
