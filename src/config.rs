//! The `[output.latex]` section of `book.toml`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct LatexConfig {
    /// Chapter names that will not be exported.
    pub ignores: Vec<String>,

    /// Write a `.tex` file.
    pub latex: bool,

    /// Write a `.pdf` file (requires the `pdf` feature).
    pub pdf: bool,

    /// Write all chapters concatenated into a single `.md` file.
    pub markdown: bool,

    /// LaTeX template to use instead of the built-in one, relative to the
    /// book's root directory.
    pub custom_template: Option<PathBuf>,

    /// Contents of the `\date{}` macro.
    pub date: Option<String>,
}

impl Default for LatexConfig {
    fn default() -> Self {
        Self {
            ignores: Vec::new(),
            latex: true,
            pdf: false,
            markdown: false,
            custom_template: None,
            date: Some(r"\today".to_string()),
        }
    }
}
