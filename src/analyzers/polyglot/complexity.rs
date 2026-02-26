//! Polyglot complexity analyzer.
//!
//! Analyzes code complexity across multiple languages:
//! - Function/method length
//! - File length
//! - Nesting depth
//! - Parameter count

use async_trait::async_trait;
use std::path::Path;
use std::time::Instant;
use tracing::debug;
use walkdir::WalkDir;

use super::language::Language;
use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Default thresholds for complexity metrics.
const MAX_FUNCTION_LINES: usize = 50;
const MAX_FILE_LINES: usize = 500;
const MAX_NESTING_DEPTH: usize = 4;
const MAX_PARAMS: usize = 5;

/// Polyglot complexity analyzer.
///
/// Works across Rust, Python, Go, TypeScript, JavaScript, and more.
pub struct ComplexityAnalyzer {
    id: String,
    max_function_lines: usize,
    max_file_lines: usize,
    max_nesting_depth: usize,
    max_params: usize,
}

impl ComplexityAnalyzer {
    /// Create a new complexity analyzer with default thresholds.
    pub fn new() -> Self {
        Self {
            id: "complexity".to_string(),
            max_function_lines: MAX_FUNCTION_LINES,
            max_file_lines: MAX_FILE_LINES,
            max_nesting_depth: MAX_NESTING_DEPTH,
            max_params: MAX_PARAMS,
        }
    }

    /// Analyze a single file for complexity issues.
    fn analyze_file(&self, file_path: &Path, content: &str, lang: Language) -> Vec<Finding> {
        let mut findings = Vec::new();
        let relative_path = file_path.display().to_string();
        let lines: Vec<&str> = content.lines().collect();

        // Skip unknown languages
        if lang == Language::Unknown {
            return findings;
        }

        // Check file length
        if lines.len() > self.max_file_lines {
            findings.push(Finding {
                id: "complexity/file-too-long".to_string(),
                message: format!(
                    "File has {} lines (max: {})",
                    lines.len(),
                    self.max_file_lines
                ),
                severity: Severity::Warning,
                dimension: Dimension::Complexity,
                location: Some(Location {
                    file: relative_path.clone(),
                    line: None,
                    column: None,
                }),
                rule: Some("file-length".to_string()),
                suggestion: Some("Consider splitting into smaller modules".to_string()),
            });
        }

        // Analyze functions
        let function_patterns = lang.function_patterns();
        let mut in_function = false;
        let mut function_start = 0;
        let mut function_name = String::new();
        let mut brace_depth = 0;
        let mut max_depth_in_function = 0;

        for (line_num, line) in lines.iter().enumerate() {
            let trimmed = line.trim();

            // Detect function start
            let is_function_start = function_patterns.iter().any(|p| trimmed.starts_with(p));

            if is_function_start && !in_function {
                in_function = true;
                function_start = line_num + 1;
                max_depth_in_function = 0;
                function_name = self.extract_function_name(trimmed, lang);

                // Check parameter count
                let param_count = self.count_params(trimmed, lang);
                if param_count > self.max_params {
                    findings.push(Finding {
                        id: "complexity/too-many-params".to_string(),
                        message: format!(
                            "Function '{}' has {} parameters (max: {})",
                            function_name, param_count, self.max_params
                        ),
                        severity: Severity::Warning,
                        dimension: Dimension::Complexity,
                        location: Some(Location {
                            file: relative_path.clone(),
                            line: Some(line_num as u32 + 1),
                            column: None,
                        }),
                        rule: Some("parameter-count".to_string()),
                        suggestion: Some("Consider grouping parameters into a struct/object".to_string()),
                    });
                }
            }

            // Track nesting depth (brace-based languages)
            if in_function {
                let open = trimmed.matches('{').count() + trimmed.matches('(').count();
                let close = trimmed.matches('}').count() + trimmed.matches(')').count();
                brace_depth += open;
                max_depth_in_function = max_depth_in_function.max(brace_depth);
                brace_depth = brace_depth.saturating_sub(close);
            }

            // For Python, track indentation as nesting
            if lang == Language::Python && in_function {
                let indent = line.len() - line.trim_start().len();
                let depth = indent / 4; // Assume 4-space indent
                max_depth_in_function = max_depth_in_function.max(depth);
            }

            // Detect function end
            let function_ended = match lang {
                Language::Python => {
                    // Python: next non-empty line at base indentation
                    in_function && !trimmed.is_empty() && !line.starts_with(' ') && !line.starts_with('\t')
                        && line_num > function_start
                }
                _ => {
                    // Brace languages: closing brace at depth 0
                    in_function && brace_depth == 0 && trimmed.contains('}')
                }
            };

            if function_ended {
                let function_lines = line_num + 1 - function_start;

                // Check function length
                if function_lines > self.max_function_lines {
                    findings.push(Finding {
                        id: "complexity/function-too-long".to_string(),
                        message: format!(
                            "Function '{}' has {} lines (max: {})",
                            function_name, function_lines, self.max_function_lines
                        ),
                        severity: Severity::Warning,
                        dimension: Dimension::Complexity,
                        location: Some(Location {
                            file: relative_path.clone(),
                            line: Some(function_start as u32),
                            column: None,
                        }),
                        rule: Some("function-length".to_string()),
                        suggestion: Some("Consider extracting helper functions".to_string()),
                    });
                }

                // Check nesting depth
                if max_depth_in_function > self.max_nesting_depth {
                    findings.push(Finding {
                        id: "complexity/deep-nesting".to_string(),
                        message: format!(
                            "Function '{}' has nesting depth {} (max: {})",
                            function_name, max_depth_in_function, self.max_nesting_depth
                        ),
                        severity: Severity::Advisory,
                        dimension: Dimension::Complexity,
                        location: Some(Location {
                            file: relative_path.clone(),
                            line: Some(function_start as u32),
                            column: None,
                        }),
                        rule: Some("nesting-depth".to_string()),
                        suggestion: Some("Consider early returns or extracting logic".to_string()),
                    });
                }

                in_function = false;
                brace_depth = 0;
            }
        }

        findings
    }

    /// Extract function name based on language.
    fn extract_function_name(&self, line: &str, lang: Language) -> String {
        match lang {
            Language::Rust => {
                line.split("fn ")
                    .nth(1)
                    .and_then(|s| s.split('<').next())
                    .and_then(|s| s.split('(').next())
                    .unwrap_or("unknown")
                    .trim()
                    .to_string()
            }
            Language::Python => {
                line.split("def ")
                    .nth(1)
                    .and_then(|s| s.split('(').next())
                    .unwrap_or("unknown")
                    .trim()
                    .to_string()
            }
            Language::Go => {
                line.split("func ")
                    .nth(1)
                    .and_then(|s| s.split('(').next())
                    .unwrap_or("unknown")
                    .trim()
                    .to_string()
            }
            Language::TypeScript | Language::JavaScript => {
                if line.contains("function ") {
                    line.split("function ")
                        .nth(1)
                        .and_then(|s| s.split('(').next())
                        .unwrap_or("unknown")
                        .trim()
                        .to_string()
                } else {
                    // Arrow function: const name = ...
                    line.split(|c| c == ' ' || c == ':')
                        .nth(1)
                        .unwrap_or("unknown")
                        .trim()
                        .to_string()
                }
            }
            _ => "unknown".to_string(),
        }
    }

    /// Count function parameters based on language.
    fn count_params(&self, line: &str, _lang: Language) -> usize {
        // Extract content between parentheses
        if let Some(start) = line.find('(') {
            if let Some(end) = line.rfind(')') {
                if end > start {
                    let params = &line[start + 1..end];
                    if params.trim().is_empty() {
                        return 0;
                    }
                    // Count commas, handling nested generics
                    let mut count = 0;
                    let mut depth: i32 = 0;
                    for c in params.chars() {
                        match c {
                            '<' | '(' | '[' | '{' => depth += 1,
                            '>' | ')' | ']' | '}' => depth = (depth - 1).max(0),
                            ',' if depth == 0 => count += 1,
                            _ => {}
                        }
                    }
                    return count + 1;
                }
            }
        }
        0
    }
}

impl Default for ComplexityAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for ComplexityAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Polyglot Complexity Analyzer"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Complexity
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

        debug!(findings = findings.len(), "polyglot complexity analysis complete");

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Complexity,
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
    fn test_complexity_analyzer_id() {
        let analyzer = ComplexityAnalyzer::new();
        assert_eq!(analyzer.id(), "complexity");
        assert_eq!(analyzer.dimension(), Dimension::Complexity);
    }

    #[test]
    fn test_count_params() {
        let analyzer = ComplexityAnalyzer::new();
        assert_eq!(analyzer.count_params("fn foo()", Language::Rust), 0);
        assert_eq!(analyzer.count_params("fn foo(a: i32)", Language::Rust), 1);
        assert_eq!(analyzer.count_params("fn foo(a: i32, b: String)", Language::Rust), 2);
        assert_eq!(analyzer.count_params("fn foo(a: HashMap<K, V>, b: i32)", Language::Rust), 2);
    }
}
