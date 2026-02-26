//! Polyglot analyzers - language-agnostic quality checks.
//!
//! These analyzers work across multiple programming languages by:
//! 1. Detecting file language from extension
//! 2. Using language-specific parsers/patterns
//! 3. Returning unified findings
//!
//! Supported languages: Rust, Python, Go, TypeScript, JavaScript

mod complexity;
mod documentation;
mod language;

pub use complexity::ComplexityAnalyzer;
pub use documentation::DocCoverageAnalyzer;
pub use language::Language;
