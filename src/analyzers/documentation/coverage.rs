//! Documentation coverage analyzer.

use async_trait::async_trait;
use std::path::Path;
use std::time::Instant;
use tracing::debug;
use walkdir::WalkDir;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that checks documentation coverage.
///
/// Checks for:
/// - Missing module-level documentation (//!)
/// - Missing function documentation (///)
/// - Missing struct/enum documentation
/// - Missing public item documentation
pub struct DocCoverageAnalyzer {
    id: String,
}

impl DocCoverageAnalyzer {
    /// Create a new documentation coverage analyzer.
    pub fn new() -> Self {
        Self {
            id: "doc-coverage".to_string(),
        }
    }

    /// Analyze a single Rust file for missing documentation.
    fn analyze_file(&self, file_path: &Path, content: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        let relative_path = file_path.display().to_string();
        let lines: Vec<&str> = content.lines().collect();

        // Check for module documentation
        let has_module_doc = lines.iter().any(|line| line.trim().starts_with("//!"));
        if !has_module_doc && !relative_path.contains("mod.rs") {
            // mod.rs files often just re-export, so skip them
            findings.push(Finding {
                id: "doc-coverage/missing-module-doc".to_string(),
                message: "Missing module-level documentation".to_string(),
                severity: Severity::Advisory,
                dimension: Dimension::Documentation,
                location: Some(Location {
                    file: relative_path.clone(),
                    line: Some(1),
                    column: None,
                }),
                rule: Some("module-doc".to_string()),
                suggestion: Some("Add //! documentation at the top of the file".to_string()),
            });
        }

        // Track if previous line was a doc comment
        let mut prev_was_doc = false;

        for (line_num, line) in lines.iter().enumerate() {
            let trimmed = line.trim();

            // Track doc comments
            if trimmed.starts_with("///") || trimmed.starts_with("//!") {
                prev_was_doc = true;
                continue;
            }

            // Check public items that need documentation
            let needs_doc = trimmed.starts_with("pub fn ")
                || trimmed.starts_with("pub async fn ")
                || trimmed.starts_with("pub struct ")
                || trimmed.starts_with("pub enum ")
                || trimmed.starts_with("pub trait ")
                || trimmed.starts_with("pub type ")
                || trimmed.starts_with("pub const ")
                || trimmed.starts_with("pub static ");

            if needs_doc && !prev_was_doc {
                // Extract item name
                let item_type = if trimmed.contains("fn ") {
                    "function"
                } else if trimmed.contains("struct ") {
                    "struct"
                } else if trimmed.contains("enum ") {
                    "enum"
                } else if trimmed.contains("trait ") {
                    "trait"
                } else if trimmed.contains("type ") {
                    "type alias"
                } else if trimmed.contains("const ") {
                    "constant"
                } else {
                    "item"
                };

                let item_name = extract_item_name(trimmed);

                findings.push(Finding {
                    id: format!("doc-coverage/missing-{}-doc", item_type.replace(' ', "-")),
                    message: format!("Public {} '{}' is missing documentation", item_type, item_name),
                    severity: Severity::Advisory,
                    dimension: Dimension::Documentation,
                    location: Some(Location {
                        file: relative_path.clone(),
                        line: Some(line_num as u32 + 1),
                        column: None,
                    }),
                    rule: Some("public-item-doc".to_string()),
                    suggestion: Some(format!("Add /// documentation above the {}", item_type)),
                });
            }

            // Reset doc tracking for non-empty, non-attribute lines
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                prev_was_doc = false;
            }
        }

        findings
    }
}

/// Extract item name from a declaration line.
fn extract_item_name(line: &str) -> String {
    // Remove "pub" prefix and extract name
    let without_pub = line
        .trim_start_matches("pub ")
        .trim_start_matches("async ");

    // Extract the identifier after the keyword
    let name = without_pub
        .split_whitespace()
        .nth(1)
        .unwrap_or("unknown")
        .split('<')
        .next()
        .unwrap_or("unknown")
        .split('(')
        .next()
        .unwrap_or("unknown")
        .split(':')
        .next()
        .unwrap_or("unknown");

    name.to_string()
}

impl Default for DocCoverageAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for DocCoverageAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Documentation Coverage Analyzer"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Documentation
    }

    async fn is_available(&self) -> bool {
        true // Always available - uses built-in analysis
    }

    async fn analyze(&self, project_path: &Path, _config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();
        let mut findings = Vec::new();

        // Walk through Rust source files
        let src_path = project_path.join("src");
        for entry in WalkDir::new(&src_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        {
            let file_path = entry.path();

            let Ok(content) = std::fs::read_to_string(file_path) else {
                continue;
            };

            let relative_path = file_path
                .strip_prefix(project_path)
                .unwrap_or(file_path);

            let file_findings = self.analyze_file(relative_path, &content);
            findings.extend(file_findings);
        }

        debug!(findings = findings.len(), "documentation analysis complete");

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Documentation,
            findings,
            duration_ms,
            success: true,
            message: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_doc_coverage_analyzer_id() {
        let analyzer = DocCoverageAnalyzer::new();
        assert_eq!(analyzer.id(), "doc-coverage");
        assert_eq!(analyzer.dimension(), Dimension::Documentation);
    }

    #[test]
    fn test_extract_item_name() {
        assert_eq!(extract_item_name("pub fn foo()"), "foo");
        assert_eq!(extract_item_name("pub struct Bar<T>"), "Bar");
        assert_eq!(extract_item_name("pub enum Baz { }"), "Baz");
    }
}
