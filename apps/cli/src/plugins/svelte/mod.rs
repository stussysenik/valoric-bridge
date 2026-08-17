use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::ir::component::{Component, ComponentLibrary};
use crate::ir::drift::{DriftItem, DriftReport, Severity};
use crate::ir::token::{TokenDocument, TokenType};

use crate::plugins::CodeGenerator;

pub struct SvelteGenerator;

impl CodeGenerator for SvelteGenerator {
    fn name(&self) -> &str {
        "svelte"
    }

    fn file_extension(&self) -> &str {
        "svelte"
    }

    fn generate_component(
        &self,
        component: &Component,
        tokens: &TokenDocument,
    ) -> Result<String> {
        let mut script = String::from("<script lang=\"ts\">\n");
        script.push_str("  // Valoric Bridge — Auto-generated component\n");

        for prop in &component.props {
            let ts_type = match prop.prop_type.as_str() {
                "color" => "string",
                "number" => "number",
                "boolean" => "boolean",
                _ => "string",
            };
            if let Some(ref default) = prop.default_value {
                script.push_str(&format!(
                    "  export let {}: {} = \"{}\";\n",
                    prop.name, ts_type, default
                ));
            } else {
                script.push_str(&format!("  export let {}: {};\n", prop.name, ts_type));
            }
        }

        script.push_str("</script>\n\n");
        script.push_str(&format!("<div class=\"{}\">\n", component.name.to_lowercase().replace(' ', "-")));

        for prop in &component.props {
            script.push_str(&format!("  {{#{prop}}}\n", prop = prop.name));
        }

        script.push_str("</div>\n");
        Ok(script)
    }

    fn generate_token_file(&self, tokens: &TokenDocument) -> Result<String> {
        let mut output =
            String::from("// Valoric Bridge — Auto-generated design tokens\n\n");

        for token in &tokens.tokens {
            let const_name = token.name.replace('-', "_").to_uppercase();
            output.push_str(&format!(
                "export const {} = '{}';\n",
                const_name, token.value
            ));
        }

        output.push_str("\nexport const tokens = {\n");
        for token in &tokens.tokens {
            output.push_str(&format!(
                "  '{}': {},\n",
                token.name,
                token.name.replace('-', "_").to_uppercase()
            ));
        }
        output.push_str("} as const;\n");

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

pub fn apply_tokens_to_svelte_component(
    source: &str,
    tokens: &TokenDocument,
) -> Result<String> {
    let mut result = source.to_string();

    for token in &tokens.tokens {
        if token.token_type == TokenType::Color {
            let pattern = format!("\"{}\"", token.value);
            let replacement = format!("${{{}}}", token.name.replace('-', "_"));
            result = result.replace(&pattern, &replacement);
        }
    }

    Ok(result)
}
