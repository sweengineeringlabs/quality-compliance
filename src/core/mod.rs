//! Core implementation layer.
//!
//! Contains the main business logic including configuration,
//! analyzer orchestration, and reporting.

pub mod config;
pub mod engine;
pub mod reporters;

// Re-export key types
pub use config::Config;
pub use engine::{ComplianceStatus, Engine};
pub use reporters::{JsonReporter, TextReporter};
