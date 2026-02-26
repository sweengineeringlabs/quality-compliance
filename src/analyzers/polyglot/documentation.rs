//! Polyglot documentation coverage analyzer.
//!
//! Checks for missing documentation across multiple languages:
//! - Module/file-level documentation
//! - Function/method documentation
//! - Class/struct documentation
//! - Public API documentation

use async_trait::async_trait;
use std::path::Path;
use std::time::Instant;
use tracing::debug;
use walkdir::WalkDir;

use super::language::Language;
use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Polyglot documentation coverage analyzer.
///
/// Works across Rust, Python, Go, TypeScript, JavaScript, and more.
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

    /// Analyze a single file for missing documentation.
    fn analyze_file(&self, file_path: &Path, content: &str, lang: Language) -> Vec<Finding> {
        let mut findings = Vec::new();
        let relative_path = file_path.display().to_string();
        let lines: Vec<&str> = content.lines().collect();

        // Skip unknown languages
        if lang == Language::Unknown {
            return findings;
        }

        let comment_syntax = lang.comment_syntax();

        // Check for module-level documentation
        let has_module_doc = self.has_module_doc(&lines, lang);
        if !has_module_doc && !relative_path.contains("mod.rs") && !relative_path.contains("__init__.py") {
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
                suggestion: Some(self.module_doc_suggestion(lang)),
            });
        }

        // Check public items
        let mut prev_was_doc = false;

        for (line_num, line) in lines.iter().enumerate() {
            let trimmed = line.trim();

            // Track documentation comments
            if self.is_doc_comment(trimmed, lang) {
                prev_was_doc = true;
                continue;
            }

            // Check if this line declares a public item
            if let Some(item_type) = self.get_public_item_type(trimmed, lang) {
                if !prev_was_doc {
                    let item_name = self.extract_item_name(trimmed, lang);
                    findings.push(Finding {
                        id: format!("doc-coverage/missing-{}-doc", item_type),
                        message: format!(
                            "Public {} '{}' is missing documentation",
                            item_type, item_name
                        ),
                        severity: Severity::Advisory,
                        dimension: Dimension::Documentation,
                        location: Some(Location {
                            file: relative_path.clone(),
                            line: Some(line_num as u32 + 1),
                            column: None,
                        }),
                        rule: Some("public-item-doc".to_string()),
                        suggestion: Some(self.item_doc_suggestion(lang, item_type)),
                    });
                }
            }

            // Reset doc tracking for non-empty, non-comment lines
            if !trimmed.is_empty()
                && !trimmed.starts_with(comment_syntax.line)
                && !trimmed.starts_with('#')
                && !trimmed.starts_with('@')
            {
                prev_was_doc = false;
            }
        }

        findings
    }

    /// Check if file has module-level documentation.
    fn has_module_doc(&self, lines: &[&str], lang: Language) -> bool {
        match lang {
            Language::Rust => {
                lines.iter().take(10).any(|l| l.trim().starts_with("//!"))
            }
            Language::Python => {
                // Check for module docstring
                let first_code = lines.iter()
                    .skip_while(|l| l.trim().is_empty() || l.trim().starts_with('#'))
                    .next();
                first_code.is_some_and(|l| l.trim().starts_with("\"\"\"") || l.trim().starts_with("'''"))
            }
            Language::Go => {
                // Go uses // Package comment above package declaration
                lines.iter().take(10).any(|l| l.trim().starts_with("// Package"))
            }
            Language::TypeScript | Language::JavaScript => {
                // JSDoc at top of file
                lines.iter().take(5).any(|l| l.trim().starts_with("/**"))
            }
            _ => true, // Don't flag for unsupported languages
        }
    }

    /// Check if line is a documentation comment.
    fn is_doc_comment(&self, line: &str, lang: Language) -> bool {
        match lang {
            Language::Rust => {
                line.starts_with("///") || line.starts_with("//!")
            }
            Language::Python => {
                line.starts_with("\"\"\"") || line.starts_with("'''")
            }
            Language::Go => {
                line.starts_with("//")
            }
            Language::TypeScript | Language::JavaScript => {
                line.starts_with("/**") || line.starts_with("*") || line.starts_with("*/")
            }
            Language::Java | Language::CSharp => {
                line.starts_with("///") || line.starts_with("/**")
            }
            _ => false,
        }
    }

    /// Get public item type if line declares one.
    fn get_public_item_type(&self, line: &str, lang: Language) -> Option<&'static str> {
        match lang {
            Language::Rust => {
                if line.starts_with("pub fn ") || line.starts_with("pub async fn ") {
                    Some("function")
                } else if line.starts_with("pub struct ") {
                    Some("struct")
                } else if line.starts_with("pub enum ") {
                    Some("enum")
                } else if line.starts_with("pub trait ") {
                    Some("trait")
                } else if line.starts_with("pub type ") {
                    Some("type")
                } else if line.starts_with("pub const ") {
                    Some("constant")
                } else {
                    None
                }
            }
            Language::Python => {
                // Python: public = doesn't start with _
                if line.starts_with("def ") && !line.contains("def _") {
                    Some("function")
                } else if line.starts_with("class ") && !line.contains("class _") {
                    Some("class")
                } else {
                    None
                }
            }
            Language::Go => {
                // Go: public = starts with uppercase
                if line.starts_with("func ") {
                    let name = line.split("func ").nth(1)?.chars().next()?;
                    if name.is_uppercase() {
                        return Some("function");
                    }
                }
                if line.starts_with("type ") {
                    let rest = line.strip_prefix("type ")?;
                    let name = rest.chars().next()?;
                    if name.is_uppercase() {
                        return Some("type");
                    }
                }
                None
            }
            Language::TypeScript | Language::JavaScript => {
                if line.starts_with("export function ") || line.starts_with("export async function ") {
                    Some("function")
                } else if line.starts_with("export class ") {
                    Some("class")
                } else if line.starts_with("export interface ") {
                    Some("interface")
                } else if line.starts_with("export type ") {
                    Some("type")
                } else if line.starts_with("export const ") {
                    Some("constant")
                } else {
                    None
                }
            }
            Language::Java => {
                if line.starts_with("public ") {
                    if line.contains(" class ") {
                        Some("class")
                    } else if line.contains("(") {
                        Some("method")
                    } else {
                        Some("field")
                    }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Extract item name from declaration.
    fn extract_item_name(&self, line: &str, lang: Language) -> String {
        match lang {
            Language::Rust => {
                let keywords = ["pub ", "async ", "fn ", "struct ", "enum ", "trait ", "type ", "const "];
                let mut result = line;
                for kw in keywords {
                    result = result.trim_start_matches(kw);
                }
                result.split(|c| c == '<' || c == '(' || c == ':' || c == ' ' || c == '{')
                    .next()
                    .unwrap_or("unknown")
                    .to_string()
            }
            Language::Python => {
                line.split(|c| c == '(' || c == ':')
                    .next()
                    .unwrap_or("")
                    .replace("def ", "")
                    .replace("class ", "")
                    .trim()
                    .to_string()
            }
            Language::Go => {
                line.split(|c| c == '(' || c == ' ' || c == '{')
                    .find(|s| !s.is_empty() && *s != "func" && *s != "type")
                    .unwrap_or("unknown")
                    .to_string()
            }
            _ => "unknown".to_string(),
        }
    }

    /// Get suggestion for module documentation.
    fn module_doc_suggestion(&self, lang: Language) -> String {
        match lang {
            Language::Rust => "Add //! documentation at the top of the file".to_string(),
            Language::Python => "Add a module docstring at the top of the file".to_string(),
            Language::Go => "Add // Package comment above package declaration".to_string(),
            Language::TypeScript | Language::JavaScript => "Add /** JSDoc */ at the top of the file".to_string(),
            _ => "Add documentation at the top of the file".to_string(),
        }
    }

    /// Get suggestion for item documentation.
    fn item_doc_suggestion(&self, lang: Language, item_type: &str) -> String {
        match lang {
            Language::Rust => format!("Add /// documentation above the {}", item_type),
            Language::Python => format!("Add a docstring to the {}", item_type),
            Language::Go => format!("Add // comment above the {}", item_type),
            Language::TypeScript | Language::JavaScript => format!("Add /** JSDoc */ above the {}", item_type),
            _ => format!("Add documentation above the {}", item_type),
        }
    }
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
        "Polyglot Documentation Analyzer"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Documentation
    }

    async fn is_available(&self) -> bool {
        true // Always available - built-in analysis
    }

    async fn analyze(&self, project_path: &Path, _config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();
        let mut findings = Vec::new();

        // Walk through source files
        let src_path = project_path.join("src");
        let walk_path = if src_path.exists() { &src_path } else { project_path };

        for entry in WalkDir::new(walk_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let file_path = entry.path();
            let lang = Language::from_path(file_path);

            // Skip unknown languages
            if lang == Language::Unknown {
                continue;
            }

            let Ok(content) = std::fs::read_to_string(file_path) else {
                continue;
            };

            let relative_path = file_path.strip_prefix(project_path).unwrap_or(file_path);
            let file_findings = self.analyze_file(relative_path, &content, lang);
            findings.extend(file_findings);
        }

        debug!(findings = findings.len(), "polyglot doc coverage analysis complete");

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Documentation,
            findings,
            duration_ms: start.elapsed().as_millis() as u64,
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
    fn test_is_doc_comment() {
        let analyzer = DocCoverageAnalyzer::new();
        assert!(analyzer.is_doc_comment("/// This is a doc", Language::Rust));
        assert!(analyzer.is_doc_comment("//! Module doc", Language::Rust));
        assert!(!analyzer.is_doc_comment("// Regular comment", Language::Rust));
        assert!(analyzer.is_doc_comment("\"\"\"docstring\"\"\"", Language::Python));
    }
}
