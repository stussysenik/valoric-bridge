use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tree_sitter::{Parser, Query, QueryCursor};

pub struct JsTsScanner;

#[derive(Debug, Clone)]
pub struct JsToken {
    pub name: String,
    pub value: String,
    pub file: String,
}

impl JsTsScanner {
    pub fn new() -> Self {
        Self
    }

    pub fn scan_file(&self, path: &Path) -> Result<Vec<JsToken>> {
        let source = fs::read_to_string(path)?;
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_typescript::language_typescript())?;

        let tree = parser.parse(&source, None).unwrap();
        let mut tokens = Vec::new();

        self.extract_const_declarations(&tree.root_node(), &source, &path.display().to_string(), &mut tokens);

        Ok(tokens)
    }

    fn extract_const_declarations(
        &self,
        node: &tree_sitter::Node,
        source: &str,
        file: &str,
        tokens: &mut Vec<JsToken>,
    ) {
        if node.kind() == "lexical_declaration" {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "variable_declarator" {
                    if let (Some(name_node), Some(value_node)) = (child.child(0), child.child(2)) {
                        let name = &source[name_node.start_byte()..name_node.end_byte()];
                        let value = &source[value_node.start_byte()..value_node.end_byte()];

                        if name.to_uppercase() == name && value.starts_with('\'') || value.starts_with('"') {
                            tokens.push(JsToken {
                                name: name.to_string(),
                                value: value.trim_matches('\'').trim_matches('"').to_string(),
                                file: file.to_string(),
                            });
                        }
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.extract_const_declarations(&child, source, file, tokens);
        }
    }

    pub fn scan_dir(&self, dir: &Path) -> Result<Vec<JsToken>> {
        let mut all_tokens = Vec::new();
        self.scan_dir_recursive(dir, &mut all_tokens)?;
        Ok(all_tokens)
    }

    fn scan_dir_recursive(&self, dir: &Path, tokens: &mut Vec<JsToken>) -> Result<()> {
        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().and_then(|n| n.to_str()) != Some("node_modules") {
                        self.scan_dir_recursive(&path, tokens)?;
                    }
                } else if let Some(ext) = path.extension() {
                    if ext == "js" || ext == "ts" || ext == "tsx" || ext == "jsx" {
                        tokens.extend(self.scan_file(&path)?);
                    }
                }
            }
        }
        Ok(())
    }
}
