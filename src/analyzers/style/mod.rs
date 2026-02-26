//! Style analyzers.

mod clippy;
mod idioms;
mod rustfmt;

pub use clippy::ClippyAnalyzer;
pub use idioms::IdiomsAnalyzer;
pub use rustfmt::RustfmtAnalyzer;
