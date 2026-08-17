use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::ir::drift::{DriftItem, DriftReport, Severity};
use crate::ir::token::TokenDocument;

pub fn generate_css_fixes(report: &DriftReport, output_dir: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(output_dir)?;
    let mut generated = Vec::new();

    let missing: Vec<&DriftItem> = report.drift_items.iter()
        .filter(|d| d.severity == Severity::Missing)
        .collect();

    if missing.is_empty() {
        return Ok(generated);
    }

    let mut content = String::from(":root {\n");
    for item in &missing {
        if let Some(ref expected) = item.expected_value {
            content.push_str(&format!("  {}: {};\n", item.token_name, expected));
        }
    }
    content.push_str("}\n");

    let path = output_dir.join("valoric-tokens.css");
    fs::write(&path, content)?;
    generated.push(path.display().to_string());

    Ok(generated)
}

pub fn generate_tailwind_extension(tokens: &TokenDocument) -> Result<String> {
    let mut colors = String::new();
    let mut spacing = String::new();

    for token in &tokens.tokens {
        match token.token_type {
            crate::ir::token::TokenType::Color => {
                if !colors.is_empty() { colors.push_str(",\n    "); }
                colors.push_str(&format!("'{}': '{}'", token.name, token.value));
            }
            crate::ir::token::TokenType::Spacing => {
                if !spacing.is_empty() { spacing.push_str(",\n    "); }
                spacing.push_str(&format!("'{}': '{}'", token.name, token.value));
            }
            _ => {}
        }
    }

    let output = format!(
        "// Valoric Bridge — Auto-generated Tailwind extension\n\
         // Add to your tailwind.config.js theme.extend block\n\n\
         module.exports = {{\n\
         theme: {{\n\
         extend: {{\n\
         colors: {{\n    {}\
         }},\n\
         spacing: {{\n    {}\
         }},\n\
         }},\n\
         }},\n\
         }};\n",
        colors, spacing
    );

    Ok(output)
}

pub fn generate_typescript_constants(tokens: &TokenDocument) -> String {
    let mut output = String::from("// Valoric Bridge — Auto-generated design tokens\n\n");

    for token in &tokens.tokens {
        let const_name = token.name.replace('-', "_").to_uppercase();
        output.push_str(&format!("export const {} = '{}';\n", const_name, token.value));
    }

    output.push_str("\n");
    output.push_str("export const tokens = {\n");
    for token in &tokens.tokens {
        let const_name = token.name.replace('-', "_").to_uppercase();
        output.push_str(&format!("  {}: {},\n", token.name, const_name));
    }
    output.push_str("} as const;\n");

    output
}
