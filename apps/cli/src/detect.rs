use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use colored::Colorize;
use tree_sitter::{Parser, Query, QueryCursor};

use crate::ir::drift::{DriftItem, DriftReport, Severity};
use crate::ir::token::TokenDocument;

pub struct CodebaseTokenMap {
    pub tokens: HashMap<String, Vec<String>>,
}

impl CodebaseTokenMap {
    pub fn new() -> Self {
        Self { tokens: HashMap::new() }
    }

    pub fn insert(&mut self, name: String, file: String) {
        self.tokens.entry(name).or_default().push(file);
    }

    pub fn contains(&self, name: &str) -> bool {
        self.tokens.contains_key(name)
    }

    pub fn get(&self, name: &str) -> Option<&Vec<String>> {
        self.tokens.get(name)
    }
}

pub fn scan_codebase(path: &Path) -> Result<CodebaseTokenMap> {
    let mut map = CodebaseTokenMap::new();
    scan_dir(path, &mut map)?;
    Ok(map)
}

fn scan_dir(path: &Path, map: &mut CodebaseTokenMap) -> Result<()> {
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name != "node_modules" && name != ".git" && name != "dist" && name != "target" {
                    scan_dir(&p, map)?;
                }
            } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                match ext {
                    "css" => scan_css(&p, map)?,
                    "scss" | "sass" => scan_css(&p, map)?,
                    "js" | "ts" | "tsx" | "jsx" => scan_js(&p, map)?,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn scan_css(path: &Path, map: &mut CodebaseTokenMap) -> Result<()> {
    let content = fs::read_to_string(path)?;
    let file_str = path.display().to_string();

    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_css::language())?;
    let tree = parser.parse(&content, None).with_context(|| "Failed to parse CSS")?;

    let query_str = r#"
        (declaration
            (plain_value) @value)
    "#;
    let query = Query::new(&tree_sitter_css::language(), query_str)?;
    let mut cursor = QueryCursor::new();

    let matches = cursor.matches(&query, tree.root_node(), content.as_bytes());
    for m in matches {
        for capture in m.captures {
            let text = capture.node.utf8_text(content.as_bytes())?;
            if text.starts_with("--") {
                map.insert(text.to_string(), file_str.clone());
            }
        }
    }

    let var_usage = r#"
        (call_expression
            function: (identifier) @func
            arguments: (arguments (plain_value) @var))
    "#;
    let query = Query::new(&tree_sitter_css::language(), var_usage)?;
    let mut cursor = QueryCursor::new();
    let matches = cursor.matches(&query, tree.root_node(), content.as_bytes());
    for m in matches {
        for capture in m.captures {
            if capture.index == 1 {
                let text = capture.node.utf8_text(content.as_bytes())?;
                if text.starts_with("--") && !text.starts_with("---") {
                    map.insert(text.to_string(), file_str.clone());
                }
            }
        }
    }

    Ok(())
}

fn scan_js(path: &Path, map: &mut CodebaseTokenMap) -> Result<()> {
    let content = fs::read_to_string(path)?;
    let file_str = path.display().to_string();

    let mut parser = Parser::new();
    let lang = tree_sitter_typescript::language_typescript();
    parser.set_language(&lang)?;
    let tree = parser.parse(&content, None);

    let tree = match tree {
        Some(t) => t,
        None => return Ok(()),
    };

    let query_str = r#"
        (variable_declarator
            name: (identifier) @name
            value: (string (string_fragment) @value))
    "#;
    let query = Query::new(&lang, query_str)?;
    let mut cursor = QueryCursor::new();

    let matches = cursor.matches(&query, tree.root_node(), content.as_bytes());
    for m in matches {
        for capture in m.captures {
            let text = capture.node.utf8_text(content.as_bytes())?;
            if text.starts_with("--") || text.contains("color") || text.contains("spacing") {
                map.insert(text.to_string(), file_str.clone());
            }
        }
    }

    Ok(())
}

pub fn detect_drift(
    design_tokens: &TokenDocument,
    codebase_tokens: &CodebaseTokenMap,
    project: &str,
    codebase_path: &str,
) -> DriftReport {
    let mut report = DriftReport::new(project, codebase_path);
    report.total_tokens = design_tokens.tokens.len();

    for token in &design_tokens.tokens {
        if codebase_tokens.contains(&token.name) {
            report.matched += 1;
        } else {
            let normalized = normalize_name(&token.name);
            if codebase_tokens.contains(&normalized) {
                report.matched += 1;
            } else {
                report.drift_items.push(DriftItem {
                    token_name: token.name.clone(),
                    expected_value: Some(token.value.clone()),
                    actual_value: None,
                    file: None,
                    severity: Severity::Missing,
                });
            }
        }
    }

    let total = report.total_tokens.max(1) as f64;
    let drift = report.drift_items.len() as f64;
    report.fidelity_score = ((1.0 - drift / total) * 100.0).max(0.0) as u8;

    report
}

fn normalize_name(name: &str) -> String {
    name.replace('_', "-").replace(' ', "-").to_lowercase()
}

pub fn print_report(report: &DriftReport) {
    println!();
    println!("{}", "═".repeat(60).truecolor(147, 51, 234));
    println!("{}", "  VALORIC BRIDGE — Drift Report".bold().truecolor(147, 51, 234));
    println!("{}", "═".repeat(60).truecolor(147, 51, 234));
    println!();
    println!("  Project:     {}", report.project.cyan());
    println!("  Codebase:    {}", report.codebase_path);
    println!("  Generated:   {}", report.generated_at);
    println!();

    let score_color = if report.fidelity_score >= 90 {
        "green"
    } else if report.fidelity_score >= 70 {
        "yellow"
    } else {
        "red"
    };

    println!(
        "  Fidelity Score: {}%",
        format!("{}%", report.fidelity_score).bold().color(score_color)
    );
    println!(
        "  Total Tokens:   {}  │  Matched: {}  │  Drift: {}",
        report.total_tokens,
        report.matched.to_string().green(),
        report.drift_items.len().to_string().red()
    );
    println!();

    if report.drift_items.is_empty() {
        println!("  {}", "✓ No drift detected. Designs and code are in sync.".green());
    } else {
        println!("  {}", "Drift Items:".bold());
        println!("  {}", "─".repeat(50));

        for item in &report.drift_items {
            let sev_icon = match item.severity {
                Severity::Missing => "✗".red(),
                Severity::Mismatch => "≠".yellow(),
                Severity::Orphaned => "?".blue(),
            };

            println!(
                "  {} {}  →  expected: {}  │  actual: {}",
                sev_icon,
                item.token_name.bold(),
                item.expected_value.as_deref().unwrap_or("—").green(),
                item.actual_value.as_deref().unwrap_or("—").red(),
            );
        }
    }

    println!();
    println!("{}", "═".repeat(60).truecolor(147, 51, 234));
    println!(
        "  {} missing · {} mismatched · {} orphaned",
        report.missing_count().to_string().red(),
        report.mismatch_count().to_string().yellow(),
        report.orphaned_count().to_string().blue(),
    );
    println!();
}
