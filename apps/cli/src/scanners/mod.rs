pub mod css;
pub mod tailwind;
pub mod js_ts;

pub use css::CssScanner;
pub use tailwind::TailwindScanner;
pub use js_ts::JsTsScanner;

use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CodebaseTokenMap {
    pub tokens: HashMap<String, Vec<String>>,
    pub source_files: Vec<String>,
}

impl CodebaseTokenMap {
    pub fn new() -> Self {
        Self {
            tokens: HashMap::new(),
            source_files: Vec::new(),
        }
    }

    pub fn insert(&mut self, name: String, value: String) {
        self.tokens
            .entry(name)
            .or_default()
            .push(value);
    }

    pub fn get(&self, name: &str) -> Option<&Vec<String>> {
        self.tokens.get(name)
    }

    pub fn scan_project(project_root: &Path) -> Result<Self> {
        let mut map = Self::new();

        let css_scanner = CssScanner::new();
        for token in css_scanner.scan_dir(project_root)? {
            map.insert(token.name, token.value);
            if !map.source_files.contains(&token.file) {
                map.source_files.push(token.file.clone());
            }
        }

        let js_scanner = JsTsScanner::new();
        for token in js_scanner.scan_dir(project_root)? {
            map.insert(token.name, token.value);
            if !map.source_files.contains(&token.file) {
                map.source_files.push(token.file.clone());
            }
        }

        Ok(map)
    }
}
