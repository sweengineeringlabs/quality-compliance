//! Report formatters for different output formats.

mod json;
mod text;

pub use json::JsonReporter;
pub use text::TextReporter;
