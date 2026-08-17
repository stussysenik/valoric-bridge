use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::ir::component::Component;
use crate::ir::drift::{DriftItem, DriftReport, Severity};
use crate::ir::token::TokenDocument;

use crate::plugins::CodeGenerator;

pub struct ReactGenerator;

impl CodeGenerator for ReactGenerator {
    fn name(&self) -> &str {
        "react"
    }

    fn file_extension(&self) -> &str {
        "tsx"
    }

    fn generate_component(
        &self,
        component: &Component,
        tokens: &TokenDocument,
    ) -> Result<String> {
        let mut output = String::from("// Valoric Bridge — Auto-generated component\n\n");
        output.push_str("import React from 'react';\n\n");

        let props_name = format!("{}Props", component.name);
        output.push_str(&format!("interface {} {{\n", props_name));
        for prop in &component.props {
            let ts_type = match prop.prop_type.as_str() {
                "color" => "string",
                "number" => "number",
                "boolean" => "boolean",
                _ => "string",
            };
            output.push_str(&format!("  {}?: {};\n", prop.name, ts_type));
        }
        output.push_str("}\n\n");

        output.push_str(&format!(
            "export const {} = (props: {}) => {{\n",
            component.name, props_name
        ));
        output.push_str(&format!(
            "  return (\n    <div className=\"{}\">\n",
            component.name.to_lowercase().replace(' ', "-")
        ));

        for prop in &component.props {
            output.push_str(&format!(
                "      <div style={{{{ {}: props.{} }}}} />\n",
                prop.name, prop.name
            ));
        }

        output.push_str("    </div>\n  );\n};\n");
        Ok(output)
    }

    fn generate_token_file(&self, tokens: &TokenDocument) -> Result<String> {
        let mut output =
            String::from("// Valoric Bridge — Auto-generated design tokens\n\n");

        output.push_str("export const tokens = {\n");
        for token in &tokens.tokens {
            output.push_str(&format!(
                "  '{}': '{}',\n",
                token.name, token.value
            ));
        }
        output.push_str("} as const;\n\n");

        output.push_str("export type TokenName = keyof typeof tokens;\n");

        Ok(output)
    }

    fn generate_fix(&self, report: &DriftReport, output_dir: &Path) -> Result<Vec<String>> {
        fs::create_dir_all(output_dir)?;
        let mut generated = Vec::new();

        let missing: Vec<&DriftItem> = report
            .drift_items
            .iter()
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
}
