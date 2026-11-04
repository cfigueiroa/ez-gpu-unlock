//! Core of `ez-gpu-unlock`: the facts a probe measures on a machine, the
//! precondition checks and, next, the compatibility database (cases as data,
//! not code) and the engine that turns both into an honest verdict per GPU and
//! per upstream unlock route.
//!
//! Nothing in this crate touches the machine. Probes live in
//! `ez-gpu-unlock-detect`; presentation lives in the `ez-gpu-unlock` binary.

pub mod check;
pub mod facts;
pub mod pci;

pub use check::{CheckId, CheckResult, Severity, Status};
pub use facts::{
    Board, DisplayAdapter, Esp, FACTS_SCHEMA, Facts, Firmware, Gpu, LinuxFacts, OsKind, Tri,
};
pub use pci::{NVIDIA_VENDOR, PciId, PciParseError, PnpPci, parse_pnp_pci};
