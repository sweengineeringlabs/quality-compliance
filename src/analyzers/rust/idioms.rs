//! Rust idioms analyzer for design patterns and best practices.
//!
//! # What are Idioms?
//!
//! An "idiom" is a conventional, natural way of writing code in a language.
//! This analyzer checks whether code follows **Rust community conventions**
//! and **design patterns** - these are recommendations, not strict rules.
//!
//! Unlike enforcement analyzers (rustfmt, cargo-audit) which check for
//! objective violations, the idioms analyzer provides **guidance** that
//! teams can adopt based on their preferences.
//!
//! # Checks Performed
//!
//! | Check | Rule ID | Severity | Threshold |
//! |-------|---------|----------|-----------|
//! | Too many generic type params | `specific-over-generic` | Advisory | >3 |
//! | Too many function params | `parameter-object` | Warning | >5 |
//! | Missing builder pattern | `builder-pattern` | Advisory | >5 fields |
//! | Complex impl blocks | `specific-over-generic` | Advisory | >3 generics |
//! | Complex where clauses | `specific-over-generic` | Advisory | >4 constraints |
//!
//! # Rationale
//!
//! ## Specific over Generic
//!
//! Excessive generics increase cognitive load and compile times. Prefer
//! concrete types when the abstraction isn't needed:
//!
//! ```ignore
//! // Too generic - hard to understand, slow to compile
//! fn process<A, B, C, D, E>(a: A, b: B, c: C, d: D, e: E) -> Result<(), Error>
//!
//! // Specific - clear intent, fast compilation
//! fn process(config: &Config, items: &[Item]) -> Result<(), Error>
//! ```
//!
//! ## Builder Pattern
//!
//! Structs with many fields benefit from the builder pattern for clarity:
//!
//! ```ignore
//! // Hard to read - what does each field mean?
//! let config = Config { a: 1, b: 2, c: 3, d: 4, e: 5, f: 6 };
//!
//! // Clear - self-documenting field names
//! let config = Config::builder()
//!     .max_connections(100)
//!     .timeout_secs(30)
//!     .build()?;
//! ```
//!
//! ## Parameter Objects
//!
//! Functions with many parameters should group related params into structs:
//!
//! ```ignore
//! // Too many params - hard to call correctly
//! fn connect(host: &str, port: u16, user: &str, pass: &str, timeout: u64, retries: u8)
//!
//! // Grouped - clear and extensible
//! fn connect(config: &ConnectionConfig)
//! ```

use async_trait::async_trait;
use std::path::Path;
use std::time::Instant;
use tracing::debug;
use walkdir::WalkDir;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Thresholds for idiom checks.
const MAX_GENERIC_PARAMS: usize = 3;
const MAX_STRUCT_FIELDS_WITHOUT_BUILDER: usize = 5;
const MAX_FUNCTION_PARAMS: usize = 5;
const MAX_WHERE_CLAUSES: usize = 4;

/// Analyzer that checks for Rust idioms and design patterns.
pub struct IdiomsAnalyzer {
    id: String,
}

impl IdiomsAnalyzer {
    /// Create a new idioms analyzer.
    pub fn new() -> Self {
        Self {
            id: "idioms".to_string(),
        }
    }

    /// Analyze a single Rust file for idiom violations.
    fn analyze_file(&self, file_path: &Path, content: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        let relative_path = file_path.display().to_string();
        let lines: Vec<&str> = content.lines().collect();

        // Track struct definitions for builder pattern check
        let mut current_struct: Option<(String, usize, usize)> = None; // (name, start_line, field_count)
        let mut in_struct_body = false;
        let mut brace_depth = 0;

        for (line_num, line) in lines.iter().enumerate() {
            let trimmed = line.trim();

            // Check for generic type parameters (specific over generic)
            if trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ")
                || trimmed.starts_with("async fn ") || trimmed.starts_with("pub async fn ")
            {
                self.check_generic_params(trimmed, line_num, &relative_path, &mut findings);
                self.check_function_params(trimmed, line_num, &relative_path, &mut findings);
            }

            // Check impl blocks for excessive generics
            if trimmed.starts_with("impl") && trimmed.contains('<') {
                self.check_impl_generics(trimmed, line_num, &relative_path, &mut findings);
            }

            // Track struct definitions
            if trimmed.starts_with("struct ") || trimmed.starts_with("pub struct ") {
                let struct_name = extract_struct_name(trimmed);

                // Check if it's a tuple struct or unit struct (single line)
                if trimmed.contains('(') || (trimmed.contains(';') && !trimmed.contains('{')) {
                    // Tuple struct or unit struct, skip
                    continue;
                }

                if trimmed.contains('{') {
                    current_struct = Some((struct_name, line_num + 1, 0));
                    in_struct_body = true;
                    brace_depth = 1;
                } else {
                    // Struct definition continues on next line
                    current_struct = Some((struct_name, line_num + 1, 0));
                }
            }

            // Track entering struct body
            if current_struct.is_some() && !in_struct_body && trimmed.contains('{') {
                in_struct_body = true;
                brace_depth = 1;
            }

            // Count struct fields
            if in_struct_body {
                // Count braces
                brace_depth += trimmed.matches('{').count();
                brace_depth = brace_depth.saturating_sub(trimmed.matches('}').count());

                // Count fields (lines with : that aren't method signatures)
                if brace_depth == 1 && trimmed.contains(':') && !trimmed.starts_with("fn ")
                    && !trimmed.starts_with("pub fn ") && !trimmed.starts_with("//")
                {
                    if let Some((_, _, ref mut count)) = current_struct {
                        *count += 1;
                    }
                }

                // End of struct
                if brace_depth == 0 {
                    if let Some((name, start_line, field_count)) = current_struct.take() {
                        if field_count > MAX_STRUCT_FIELDS_WITHOUT_BUILDER {
                            // Check if there's a builder
                            let has_builder = self.has_builder_pattern(&name, content);

                            if !has_builder {
                                findings.push(Finding {
                                    id: "idioms/missing-builder".to_string(),
                                    message: format!(
                                        "Struct '{}' has {} fields - consider using builder pattern",
                                        name, field_count
                                    ),
                                    severity: Severity::Advisory,
                                    dimension: Dimension::Style,
                                    location: Some(Location {
                                        file: relative_path.clone(),
                                        line: Some(start_line as u32),
                                        column: None,
                                    }),
                                    rule: Some("builder-pattern".to_string()),
                                    suggestion: Some(format!(
                                        "Add a {}Builder struct with builder methods, or use #[derive(Builder)]",
                                        name
                                    )),
                                });
                            }
                        }
                    }
                    in_struct_body = false;
                }
            }

            // Check for where clauses (too many constraints = too generic)
            if trimmed.starts_with("where") || (trimmed.contains("where") && trimmed.contains(':')) {
                self.check_where_clause(trimmed, &lines, line_num, &relative_path, &mut findings);
            }
        }

        findings
    }

    /// Check for too many generic type parameters.
    fn check_generic_params(
        &self,
        line: &str,
        line_num: usize,
        file_path: &str,
        findings: &mut Vec<Finding>,
    ) {
        // Extract generic parameters from <T, U, V, ...>
        if let Some(start) = line.find('<') {
            if let Some(end) = line.find('>') {
                // Ensure end is after start
                if end <= start {
                    return;
                }
                let generics = &line[start + 1..end];
                // Count type parameters (split by comma, filter out lifetimes)
                let type_params: Vec<&str> = generics
                    .split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.starts_with('\'') && !s.is_empty())
                    .collect();

                if type_params.len() > MAX_GENERIC_PARAMS {
                    let func_name = extract_function_name(line);
                    findings.push(Finding {
                        id: "idioms/too-many-generics".to_string(),
                        message: format!(
                            "Function '{}' has {} generic type parameters (max: {}) - prefer specific types",
                            func_name, type_params.len(), MAX_GENERIC_PARAMS
                        ),
                        severity: Severity::Advisory,
                        dimension: Dimension::Style,
                        location: Some(Location {
                            file: file_path.to_string(),
                            line: Some(line_num as u32 + 1),
                            column: None,
                        }),
                        rule: Some("specific-over-generic".to_string()),
                        suggestion: Some(
                            "Consider using concrete types or trait objects instead of generics".to_string()
                        ),
                    });
                }
            }
        }
    }

    /// Check for too many function parameters.
    fn check_function_params(
        &self,
        line: &str,
        line_num: usize,
        file_path: &str,
        findings: &mut Vec<Finding>,
    ) {
        // Extract parameters from fn name(...)
        if let Some(start) = line.find('(') {
            if let Some(end) = line.rfind(')') {
                if end <= start {
                    return;
                }
                let params_str = &line[start + 1..end];
                if params_str.trim().is_empty() {
                    return;
                }

                // Count parameters (handle nested generics in types)
                let param_count = count_params(params_str);

                if param_count > MAX_FUNCTION_PARAMS {
                    let func_name = extract_function_name(line);
                    findings.push(Finding {
                        id: "idioms/too-many-params".to_string(),
                        message: format!(
                            "Function '{}' has {} parameters (max: {}) - consider using a parameter struct or builder",
                            func_name, param_count, MAX_FUNCTION_PARAMS
                        ),
                        severity: Severity::Warning,
                        dimension: Dimension::Style,
                        location: Some(Location {
                            file: file_path.to_string(),
                            line: Some(line_num as u32 + 1),
                            column: None,
                        }),
                        rule: Some("parameter-object".to_string()),
                        suggestion: Some(
                            "Group related parameters into a struct (Options, Config, Context, etc.)".to_string()
                        ),
                    });
                }
            }
        }
    }

    /// Check impl block for excessive generics.
    fn check_impl_generics(
        &self,
        line: &str,
        line_num: usize,
        file_path: &str,
        findings: &mut Vec<Finding>,
    ) {
        // Count generics in impl<T, U, V>
        if let Some(start) = line.find("impl<") {
            if let Some(end) = line[start..].find('>') {
                if end < 5 {
                    return;
                }
                let generics = &line[start + 5..start + end];
                let type_params: Vec<&str> = generics
                    .split(',')
                    .map(|s| s.trim().split(':').next().unwrap_or("").trim())
                    .filter(|s| !s.starts_with('\'') && !s.is_empty())
                    .collect();

                if type_params.len() > MAX_GENERIC_PARAMS {
                    findings.push(Finding {
                        id: "idioms/impl-too-generic".to_string(),
                        message: format!(
                            "impl block has {} generic parameters - may be overly abstract",
                            type_params.len()
                        ),
                        severity: Severity::Advisory,
                        dimension: Dimension::Style,
                        location: Some(Location {
                            file: file_path.to_string(),
                            line: Some(line_num as u32 + 1),
                            column: None,
                        }),
                        rule: Some("specific-over-generic".to_string()),
                        suggestion: Some(
                            "Consider if this abstraction is needed or if concrete types suffice".to_string()
                        ),
                    });
                }
            }
        }
    }

    /// Check where clause for too many constraints.
    fn check_where_clause(
        &self,
        _line: &str,
        lines: &[&str],
        line_num: usize,
        file_path: &str,
        findings: &mut Vec<Finding>,
    ) {
        // Count constraint lines (lines with : until we hit { or ;)
        let mut constraint_count = 0;
        let mut i = line_num;

        while i < lines.len() {
            let l = lines[i].trim();
            if l.contains(':') {
                constraint_count += l.matches(':').count();
            }
            if l.contains('{') || l.ends_with(';') {
                break;
            }
            i += 1;
        }

        if constraint_count > MAX_WHERE_CLAUSES {
            findings.push(Finding {
                id: "idioms/complex-where-clause".to_string(),
                message: format!(
                    "Where clause has {} constraints - may be overly complex",
                    constraint_count
                ),
                severity: Severity::Advisory,
                dimension: Dimension::Style,
                location: Some(Location {
                    file: file_path.to_string(),
                    line: Some(line_num as u32 + 1),
                    column: None,
                }),
                rule: Some("specific-over-generic".to_string()),
                suggestion: Some(
                    "Consider using trait objects or simplifying the type hierarchy".to_string()
                ),
            });
        }
    }

    /// Check if a struct has an associated builder.
    fn has_builder_pattern(&self, struct_name: &str, content: &str) -> bool {
        // Check for common builder patterns:
        // 1. StructNameBuilder struct
        // 2. builder() method
        // 3. #[derive(Builder)] or similar
        let builder_name = format!("{}Builder", struct_name);

        content.contains(&builder_name)
            || content.contains(&format!("fn builder("))
            || content.contains(&format!("impl {} {{", struct_name))
               && content.contains("fn new(")
               && content.contains("fn with_")
            || content.contains("#[derive(") && content.contains("Builder")
    }
}

/// Extract struct name from declaration line.
fn extract_struct_name(line: &str) -> String {
    line.trim_start_matches("pub ")
        .trim_start_matches("struct ")
        .split('<')
        .next()
        .unwrap_or("unknown")
        .split('{')
        .next()
        .unwrap_or("unknown")
        .split('(')
        .next()
        .unwrap_or("unknown")
        .trim()
        .to_string()
}

/// Extract function name from declaration line.
fn extract_function_name(line: &str) -> String {
    let without_prefix = line
        .trim_start_matches("pub ")
        .trim_start_matches("async ")
        .trim_start_matches("fn ");

    without_prefix
        .split('<')
        .next()
        .unwrap_or("unknown")
        .split('(')
        .next()
        .unwrap_or("unknown")
        .trim()
        .to_string()
}

/// Count parameters handling nested generics.
fn count_params(params_str: &str) -> usize {
    if params_str.trim().is_empty() {
        return 0;
    }

    let mut count = 0;
    let mut depth: i32 = 0;

    for c in params_str.chars() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = (depth - 1).max(0),
            ',' if depth == 0 => count += 1,
            _ => {}
        }
    }

    count + 1 // +1 for the last parameter
}

impl Default for IdiomsAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for IdiomsAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Rust Idioms Analyzer"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Style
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

        debug!(findings = findings.len(), "idioms analysis complete");

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Style,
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
    fn test_idioms_analyzer_id() {
        let analyzer = IdiomsAnalyzer::new();
        assert_eq!(analyzer.id(), "idioms");
        assert_eq!(analyzer.dimension(), Dimension::Style);
    }

    #[test]
    fn test_extract_struct_name() {
        assert_eq!(extract_struct_name("pub struct Foo {"), "Foo");
        assert_eq!(extract_struct_name("struct Bar<T> {"), "Bar");
        assert_eq!(extract_struct_name("pub struct Baz(i32);"), "Baz");
    }

    #[test]
    fn test_count_params() {
        assert_eq!(count_params(""), 0);
        assert_eq!(count_params("a: i32"), 1);
        assert_eq!(count_params("a: i32, b: String"), 2);
        assert_eq!(count_params("a: HashMap<K, V>, b: i32"), 2);
        assert_eq!(count_params("a: Fn(i32, i32) -> i32, b: i32"), 2);
    }

    #[test]
    fn test_has_builder() {
        let analyzer = IdiomsAnalyzer::new();

        let with_builder = "struct Config { } struct ConfigBuilder { }";
        assert!(analyzer.has_builder_pattern("Config", with_builder));

        let without_builder = "struct Config { field: i32 }";
        assert!(!analyzer.has_builder_pattern("Config", without_builder));
    }
}
