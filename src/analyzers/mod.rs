//! Built-in analyzers for various quality dimensions.
//!
//! Analyzers implement the `Analyzer` trait (SPI) and check code against
//! specific rules for their quality dimension.
//!
//! # Analyzer Categories
//!
//! ## Rust-Specific Analyzers
//!
//! These wrap Rust tooling and only work with Rust projects:
//!
//! - [`rust::ClippyAnalyzer`] - Comprehensive linting (style, complexity, correctness)
//! - [`rust::RustfmtAnalyzer`] - Code formatting
//! - [`rust::CargoAuditAnalyzer`] - Dependency vulnerabilities
//! - [`rust::IdiomsAnalyzer`] - Rust design patterns (builder, generics)
//!
//! ## Polyglot Analyzers
//!
//! These work across multiple languages (Rust, Python, Go, TypeScript, etc.):
//!
//! - [`polyglot::ComplexityAnalyzer`] - Function length, nesting, params
//! - [`polyglot::DocCoverageAnalyzer`] - Missing documentation
//!
//! ## Architecture Analyzers
//!
//! - [`architecture::LayerDependencyAnalyzer`] - Module dependency rules
//!
//! ## Dependency Analyzers
//!
//! - [`dependencies::OutdatedDepsAnalyzer`] - Outdated packages
//!
//! ## Testing Analyzers
//!
//! - [`testing::TestCoverageAnalyzer`] - Code coverage thresholds

pub mod architecture;
pub mod dependencies;
pub mod polyglot;
pub mod rust;
pub mod testing;

// Keep old modules for backwards compatibility during transition
pub mod complexity;
pub mod documentation;
pub mod security;
pub mod style;

// Re-export from new locations
pub use architecture::LayerDependencyAnalyzer;
pub use dependencies::OutdatedDepsAnalyzer;
pub use polyglot::{ComplexityAnalyzer as PolyglotComplexityAnalyzer, DocCoverageAnalyzer as PolyglotDocCoverageAnalyzer};
pub use rust::{CargoAuditAnalyzer, ClippyAnalyzer, IdiomsAnalyzer, RustfmtAnalyzer};
pub use testing::TestCoverageAnalyzer;

// Legacy re-exports (use new names above)
pub use complexity::ComplexityAnalyzer;
pub use documentation::DocCoverageAnalyzer;

use std::sync::Arc;
use crate::api::Analyzer;

/// Create all built-in analyzers.
///
/// Returns analyzers organized by category:
/// - Rust-specific: clippy, rustfmt, cargo-audit, idioms
/// - Polyglot: complexity, doc-coverage
/// - Architecture: layer-deps
/// - Dependencies: outdated-deps
/// - Testing: test-coverage
pub fn builtin_analyzers() -> Vec<Arc<dyn Analyzer>> {
    vec![
        // Rust-specific
        Arc::new(rust::RustfmtAnalyzer::new()),
        Arc::new(rust::ClippyAnalyzer::new()),
        Arc::new(rust::IdiomsAnalyzer::new()),
        Arc::new(rust::CargoAuditAnalyzer::new()),
        // Polyglot
        Arc::new(polyglot::ComplexityAnalyzer::new()),
        Arc::new(polyglot::DocCoverageAnalyzer::new()),
        // Architecture
        Arc::new(architecture::LayerDependencyAnalyzer::new()),
        // Dependencies
        Arc::new(dependencies::OutdatedDepsAnalyzer::new()),
        // Testing
        Arc::new(testing::TestCoverageAnalyzer::new()),
    ]
}

/// Create Rust-specific analyzers only.
pub fn rust_analyzers() -> Vec<Arc<dyn Analyzer>> {
    vec![
        Arc::new(rust::RustfmtAnalyzer::new()),
        Arc::new(rust::ClippyAnalyzer::new()),
        Arc::new(rust::IdiomsAnalyzer::new()),
        Arc::new(rust::CargoAuditAnalyzer::new()),
    ]
}

/// Create polyglot (language-agnostic) analyzers only.
pub fn polyglot_analyzers() -> Vec<Arc<dyn Analyzer>> {
    vec![
        Arc::new(polyglot::ComplexityAnalyzer::new()),
        Arc::new(polyglot::DocCoverageAnalyzer::new()),
    ]
}
