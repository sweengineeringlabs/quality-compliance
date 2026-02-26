//! Language detection and configuration.

use std::path::Path;

/// Supported programming languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    Python,
    Go,
    TypeScript,
    JavaScript,
    Java,
    CSharp,
    Cpp,
    C,
    Unknown,
}

impl Language {
    /// Detect language from file extension.
    pub fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|e| e.to_str()) {
            Some("rs") => Language::Rust,
            Some("py") => Language::Python,
            Some("go") => Language::Go,
            Some("ts") => Language::TypeScript,
            Some("js") | Some("mjs") | Some("cjs") => Language::JavaScript,
            Some("java") => Language::Java,
            Some("cs") => Language::CSharp,
            Some("cpp") | Some("cc") | Some("cxx") => Language::Cpp,
            Some("c") | Some("h") => Language::C,
            _ => Language::Unknown,
        }
    }

    /// Get file glob patterns for this language.
    pub fn glob_patterns(&self) -> &[&str] {
        match self {
            Language::Rust => &["**/*.rs"],
            Language::Python => &["**/*.py"],
            Language::Go => &["**/*.go"],
            Language::TypeScript => &["**/*.ts", "**/*.tsx"],
            Language::JavaScript => &["**/*.js", "**/*.jsx", "**/*.mjs"],
            Language::Java => &["**/*.java"],
            Language::CSharp => &["**/*.cs"],
            Language::Cpp => &["**/*.cpp", "**/*.cc", "**/*.cxx", "**/*.hpp"],
            Language::C => &["**/*.c", "**/*.h"],
            Language::Unknown => &[],
        }
    }

    /// Get comment syntax for this language.
    pub fn comment_syntax(&self) -> CommentSyntax {
        match self {
            Language::Rust => CommentSyntax {
                line: "//",
                doc_line: Some("///"),
                module_doc: Some("//!"),
                block_start: "/*",
                block_end: "*/",
            },
            Language::Python => CommentSyntax {
                line: "#",
                doc_line: None,  // Python uses docstrings
                module_doc: None,
                block_start: "\"\"\"",
                block_end: "\"\"\"",
            },
            Language::Go => CommentSyntax {
                line: "//",
                doc_line: Some("//"),  // Go uses // directly above
                module_doc: None,
                block_start: "/*",
                block_end: "*/",
            },
            Language::TypeScript | Language::JavaScript => CommentSyntax {
                line: "//",
                doc_line: Some("/**"),  // JSDoc
                module_doc: None,
                block_start: "/*",
                block_end: "*/",
            },
            Language::Java | Language::CSharp => CommentSyntax {
                line: "//",
                doc_line: Some("///"),
                module_doc: None,
                block_start: "/*",
                block_end: "*/",
            },
            Language::Cpp | Language::C => CommentSyntax {
                line: "//",
                doc_line: Some("///"),
                module_doc: None,
                block_start: "/*",
                block_end: "*/",
            },
            Language::Unknown => CommentSyntax {
                line: "//",
                doc_line: None,
                module_doc: None,
                block_start: "/*",
                block_end: "*/",
            },
        }
    }

    /// Get function declaration patterns for this language.
    pub fn function_patterns(&self) -> &[&str] {
        match self {
            Language::Rust => &["fn ", "pub fn ", "async fn ", "pub async fn "],
            Language::Python => &["def ", "async def "],
            Language::Go => &["func "],
            Language::TypeScript | Language::JavaScript => &[
                "function ",
                "async function ",
                "const ",  // arrow functions
                "let ",
            ],
            Language::Java => &["public ", "private ", "protected ", "void ", "static "],
            Language::CSharp => &["public ", "private ", "protected ", "void ", "static ", "async "],
            Language::Cpp | Language::C => &["void ", "int ", "char ", "bool ", "auto "],
            Language::Unknown => &[],
        }
    }

    /// Get struct/class declaration patterns for this language.
    pub fn struct_patterns(&self) -> &[&str] {
        match self {
            Language::Rust => &["struct ", "pub struct ", "enum ", "pub enum "],
            Language::Python => &["class "],
            Language::Go => &["type ", "struct "],
            Language::TypeScript => &["class ", "interface ", "type "],
            Language::JavaScript => &["class "],
            Language::Java | Language::CSharp => &["class ", "interface ", "enum "],
            Language::Cpp => &["class ", "struct "],
            Language::C => &["struct ", "typedef "],
            Language::Unknown => &[],
        }
    }
}

/// Comment syntax for a language.
#[derive(Debug, Clone)]
pub struct CommentSyntax {
    /// Single-line comment prefix
    pub line: &'static str,
    /// Documentation comment prefix (e.g., /// in Rust)
    pub doc_line: Option<&'static str>,
    /// Module-level doc comment (e.g., //! in Rust)
    pub module_doc: Option<&'static str>,
    /// Block comment start
    pub block_start: &'static str,
    /// Block comment end
    pub block_end: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_detection() {
        assert_eq!(Language::from_path(Path::new("foo.rs")), Language::Rust);
        assert_eq!(Language::from_path(Path::new("bar.py")), Language::Python);
        assert_eq!(Language::from_path(Path::new("baz.go")), Language::Go);
        assert_eq!(Language::from_path(Path::new("qux.ts")), Language::TypeScript);
        assert_eq!(Language::from_path(Path::new("unknown.xyz")), Language::Unknown);
    }
}
