use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tree_sitter::{Parser, Query, QueryCursor};

pub struct TailwindScanner;

#[derive(Debug, Clone)]
pub struct TailwindConfig {
    pub colors: HashMap<String, String>,
    pub spacing: HashMap<String, String>,
    pub source_file: String,
}

impl TailwindScanner {
    pub fn new() -> Self {
        Self
    }

    pub fn detect_config(project_root: &Path) -> Option<PathBuf> {
        let candidates = [
            project_root.join("tailwind.config.js"),
            project_root.join("tailwind.config.ts"),
            project_root.join("tailwind.config.cjs"),
            project_root.join("tailwind.config.mjs"),
        ];
        candidates.iter().find(|p| p.exists()).cloned()
    }

    pub fn scan_config(&self, config_path: &Path) -> Result<TailwindConfig> {
        let source = fs::read_to_string(config_path)?;
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_typescript::language_typescript())?;

        let tree = parser.parse(&source, None).unwrap();

        let mut config = TailwindConfig {
            colors: HashMap::new(),
            spacing: HashMap::new(),
            source_file: config_path.display().to_string(),
        };

        self.extract_colors(&tree.root_node(), &source, &mut config.colors);

        Ok(config)
    }

    fn extract_colors(
        &self,
        node: &tree_sitter::Node,
        source: &str,
        colors: &mut HashMap<String, String>,
    ) {
        if node.kind() == "pair" {
            if let Some(key_node) = node.child(0) {
                let key = &source[key_node.start_byte()..key_node.end_byte()];
                key.trim_matches('"');
                
                if key.contains("color") || key == "colors" {
                    if let Some(value_node) = node.child(1) {
                        self.collect_color_values(&value_node, source, colors);
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.extract_colors(&child, source, colors);
        }
    }

    fn collect_color_values(
        &self,
        node: &tree_sitter::Node,
        source: &str,
        colors: &mut HashMap<String, String>,
    ) {
        if node.kind() == "pair" {
            if let (Some(key_node), Some(value_node)) = (node.child(0), node.child(1)) {
                let key = source[key_node.start_byte()..key_node.end_byte()]
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
                let value = source[value_node.start_byte()..value_node.end_byte()]
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
                colors.insert(key, value);
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_color_values(&child, source, colors);
        }
    }
}
