//! Rust-specific analyzers.
//!
//! These analyzers wrap Rust tooling and are only applicable to Rust projects:
//! - `clippy` - Comprehensive linting via cargo-clippy
//! - `rustfmt` - Code formatting via rustfmt
//! - `cargo-audit` - Dependency vulnerability scanning
//! - `idioms` - Rust-specific design patterns (builder, generics)

mod cargo_audit;
mod clippy;
mod idioms;
mod rustfmt;

pub use cargo_audit::CargoAuditAnalyzer;
pub use clippy::ClippyAnalyzer;
pub use idioms::IdiomsAnalyzer;
pub use rustfmt::RustfmtAnalyzer;
