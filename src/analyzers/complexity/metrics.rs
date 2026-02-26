//! Code complexity metrics analyzer.

use async_trait::async_trait;
use std::path::Path;
use std::time::Instant;
use tracing::debug;
use walkdir::WalkDir;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Thresholds for complexity metrics.
const DEFAULT_MAX_FUNCTION_LINES: usize = 50;
const DEFAULT_MAX_FILE_LINES: usize = 500;
const DEFAULT_MAX_NESTING_DEPTH: usize = 4;
const DEFAULT_MAX_PARAMS: usize = 5;

/// Analyzer that checks code complexity metrics.
///
/// Measures:
/// - Function length (lines of code)
/// - File length
/// - Nesting depth
/// - Parameter count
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
            max_function_lines: DEFAULT_MAX_FUNCTION_LINES,
            max_file_lines: DEFAULT_MAX_FILE_LINES,
            max_nesting_depth: DEFAULT_MAX_NESTING_DEPTH,
            max_params: DEFAULT_MAX_PARAMS,
        }
    }

    /// Analyze a single Rust file for complexity issues.
    fn analyze_file(&self, file_path: &Path, content: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        let relative_path = file_path.display().to_string();
        let lines: Vec<&str> = content.lines().collect();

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

        // Track function boundaries and analyze each
        let mut in_function = false;
        let mut function_start = 0;
        let mut function_name = String::new();
        let mut brace_depth = 0;
        let mut max_depth_in_function = 0;
        let mut current_depth = 0;

        for (line_num, line) in lines.iter().enumerate() {
            let trimmed = line.trim();

            // Detect function start
            if (trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ")
                || trimmed.starts_with("async fn ") || trimmed.starts_with("pub async fn "))
                && !in_function
            {
                in_function = true;
                function_start = line_num + 1;
                current_depth = 0;
                max_depth_in_function = 0;

                // Extract function name
                function_name = trimmed
                    .split("fn ")
                    .nth(1)
                    .and_then(|s| s.split('(').next())
                    .unwrap_or("unknown")
                    .to_string();

                // Check parameter count
                if let Some(params_section) = trimmed.split('(').nth(1) {
                    let params_str = params_section.split(')').next().unwrap_or("");
                    if !params_str.is_empty() {
                        let param_count = params_str.split(',').count();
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
                                suggestion: Some("Consider using a struct to group parameters".to_string()),
                            });
                        }
                    }
                }
            }

            // Track brace depth for nesting
            let open_braces = line.matches('{').count();
            let close_braces = line.matches('}').count();

            if in_function {
                current_depth += open_braces;
                max_depth_in_function = max_depth_in_function.max(current_depth);
                current_depth = current_depth.saturating_sub(close_braces);
            }

            brace_depth += open_braces;
            brace_depth = brace_depth.saturating_sub(close_braces);

            // Detect function end (when we return to depth 0 or 1)
            if in_function && brace_depth == 0 && close_braces > 0 {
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
            }
        }

        findings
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
        "Code Complexity Analyzer"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Complexity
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

        debug!(findings = findings.len(), "complexity analysis complete");

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Complexity,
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
    fn test_complexity_analyzer_id() {
        let analyzer = ComplexityAnalyzer::new();
        assert_eq!(analyzer.id(), "complexity");
        assert_eq!(analyzer.dimension(), Dimension::Complexity);
    }
}
