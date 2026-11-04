//! Core of `ez-gpu-unlock`: the facts a probe measures on a machine, the
//! compatibility database (cases as data, not code) and the engine that turns
//! both into an honest verdict per GPU and per upstream unlock route.
//!
//! Nothing in this crate touches the machine. Probes live in
//! `ez-gpu-unlock-detect`; presentation lives in the `ez-gpu-unlock` binary.

pub mod check;
pub mod db;
pub mod facts;
pub mod pci;
pub mod verdict;

pub use check::{CheckId, CheckResult, Severity, Status};
pub use db::{
    CompatDb, DbError, Device, Generation, LinuxStatus, ProfileStatus, Route, RouteCheck, RouteId,
    WindowsProfile,
};
pub use facts::{Board, DisplayAdapter, Esp, Facts, Firmware, Gpu, LinuxFacts, OsKind, Tri};
pub use pci::{NVIDIA_VENDOR, PciId, PciParseError, PnpPci, parse_pnp_pci};
pub use verdict::{GpuReport, Outcome, Report, RouteVerdict, evaluate};
