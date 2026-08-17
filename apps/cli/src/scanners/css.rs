use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tree_sitter::{Parser, Query, QueryCursor};

pub struct CssScanner;

#[derive(Debug, Clone)]
pub struct CssToken {
    pub name: String,
    pub value: String,
    pub file: String,
}

impl CssScanner {
    pub fn new() -> Self {
        Self
    }

    pub fn scan_file(&self, path: &Path) -> Result<Vec<CssToken>> {
        let source = fs::read_to_string(path)?;
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_css::language())?;

        let tree = parser.parse(&source, None).unwrap();
        let mut cursor = tree.root_node();

        let mut tokens = Vec::new();
        self.collect_custom_properties(&cursor, &source, &path.display().to_string(), &mut tokens);

        Ok(tokens)
    }

    fn collect_custom_properties(
        &self,
        node: &tree_sitter::Node,
        source: &str,
        file: &str,
        tokens: &mut Vec<CssToken>,
    ) {
        if node.kind() == "declaration" {
            if let Some(prop_node) = node.child(0) {
                let prop_name = &source[prop_node.start_byte()..prop_node.end_byte()];
                if prop_name.starts_with("--") {
                    if let Some(value_node) = node.child(1) {
                        let value = &source[value_node.start_byte()..value_node.end_byte()];
                        tokens.push(CssToken {
                            name: prop_name.to_string(),
                            value: value.to_string(),
                            file: file.to_string(),
                        });
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_custom_properties(&child, source, file, tokens);
        }
    }

    pub fn scan_dir(&self, dir: &Path) -> Result<Vec<CssToken>> {
        let mut all_tokens = Vec::new();
        self.scan_dir_recursive(dir, &mut all_tokens)?;
        Ok(all_tokens)
    }

    fn scan_dir_recursive(&self, dir: &Path, tokens: &mut Vec<CssToken>) -> Result<()> {
        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().and_then(|n| n.to_str()) != Some("node_modules") {
                        self.scan_dir_recursive(&path, tokens)?;
                    }
                } else if let Some(ext) = path.extension() {
                    if ext == "css" || ext == "scss" {
                        tokens.extend(self.scan_file(&path)?);
                    }
                }
            }
        }
        Ok(())
    }
}
