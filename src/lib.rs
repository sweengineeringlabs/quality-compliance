//! Quality Compliance Library
//!
//! A unified, polyglot code quality enforcement tool that checks code
//! against multiple quality dimensions: style, security, architecture,
//! documentation, testing, complexity, and dependencies.
//!
//! # Architecture
//!
//! The library follows the SEA (SPI-Extension-API) pattern:
//!
//! - **SPI**: Internal service provider interface with core types and errors
//! - **Core**: Implementation layer with engine, config, and reporters
//! - **API**: Public traits for extensibility (Analyzer, Reporter, ConfigProvider)
//! - **Analyzers**: Built-in analyzers for various quality dimensions
//!
//! # Analyzer Categories
//!
//! Analyzers fall into two categories based on their nature:
//!
//! ## Enforcement Analyzers
//!
//! These check for objective violations with clear right/wrong answers:
//!
//! | Analyzer | Dimension | What it enforces |
//! |----------|-----------|------------------|
//! | `rustfmt` | Style | Code formatting standards |
//! | `cargo-audit` | Security | No known vulnerabilities in dependencies |
//! | `layer-deps` | Architecture | Module dependency rules |
//! | `test-coverage` | Testing | Minimum coverage thresholds |
//!
//! Findings are typically **Warning** or **Error** severity.
//!
//! ## Convention Analyzers
//!
//! These check for idiomatic patterns and best practices - guidance rather than rules:
//!
//! | Analyzer | Dimension | What it suggests |
//! |----------|-----------|------------------|
//! | `idioms` | Style | Builder pattern, specific over generic, parameter grouping |
//! | `complexity` | Complexity | Function length, nesting depth |
//! | `doc-coverage` | Documentation | Missing documentation |
//!
//! Findings are typically **Advisory** severity - recommendations that teams
//! can adopt based on their preferences.
//!
//! # Policy Levels
//!
//! Each dimension can be configured with a policy:
//!
//! - **Advisory**: Report findings but don't affect exit code
//! - **Warning**: Report as warnings, may affect score
//! - **Error**: Fail the compliance check
//!
//! # Example
//!
//! ```no_run
//! use std::path::Path;
//! use std::sync::Arc;
//! use qc_lib::{Engine, Config, analyzers};
//!
//! #[tokio::main]
//! async fn main() {
//!     // Load configuration
//!     let config = Config::find_and_load(Path::new(".")).unwrap();
//!
//!     // Create engine and register analyzers
//!     let mut engine = Engine::new();
//!     engine.register_all(analyzers::builtin_analyzers());
//!
//!     // Run analysis
//!     let report = engine.analyze(Path::new("."), &config).await.unwrap();
//!     println!("Score: {}/100", report.score);
//! }
//! ```

// Internal SPI layer
pub mod spi;

// Public API layer
pub mod api;

// Core implementation
pub mod core;

// Built-in analyzers
pub mod analyzers;

// Re-export key types for convenience
pub use api::{Analyzer, ConfigProvider, Reporter};
pub use core::{Config, Engine, ComplianceStatus, JsonReporter, TextReporter};
pub use spi::{
    AnalysisResult, ComplianceReport, Dimension, Finding, Location, OutputFormat,
    Policy, QcError, QcResult, ReportSummary, Severity, SeverityCounts,
};
