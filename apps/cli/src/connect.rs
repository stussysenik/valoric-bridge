use anyhow::Result;
use reqwest::Client;
use serde_json::Value;

use crate::ir::token::{Token, TokenDocument, TokenType};

pub struct PenpotClient {
    base_url: String,
    token: String,
    http: Client,
}

impl PenpotClient {
    pub fn new(base_url: &str, token: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            token: token.to_string(),
            http: Client::new(),
        }
    }

    pub async fn validate(&self) -> Result<bool> {
        let resp = self.http
            .get(format!("{}/api/rpc/command/get-profile", self.base_url))
            .header("Authorization", format!("Token {}", self.token))
            .send()
            .await?;
        Ok(resp.status().is_success())
    }

    pub async fn get_projects(&self) -> Result<Vec<Value>> {
        let resp = self.http
            .get(format!("{}/api/rpc/command/search-projects", self.base_url))
            .header("Authorization", format!("Token {}", self.token))
            .send()
            .await?
            .json::<Value>()
            .await?;

        Ok(resp.as_array().cloned().unwrap_or_default())
    }

    pub async fn get_tokens(&self, _project_id: &str) -> Result<TokenDocument> {
        let url = format!("{}/api/rpc/command/get-tokens", self.base_url);
        let resp = self.http
            .get(&url)
            .header("Authorization", format!("Token {}", self.token))
            .send()
            .await?;

        let raw: Value = resp.json().await?;
        let mut doc = TokenDocument::new("penpot");

        if let Some(tokens) = raw.get("tokens").and_then(|t| t.as_array()) {
            for token in tokens {
                if let (Some(name), Some(value)) = (
                    token.get("name").and_then(|n| n.as_str()),
                    token.get("value").and_then(|v| v.as_str()),
                ) {
                    let token_type = classify_token(name, value);
                    let category = token.get("type")
                        .and_then(|t| t.as_str())
                        .unwrap_or("custom")
                        .to_string();

                    doc.tokens.push(Token {
                        name: name.to_string(),
                        value: value.to_string(),
                        token_type,
                        category,
                        reference_id: token.get("id").and_then(|i| i.as_str()).map(String::from),
                    });
                }
            }
        }

        doc.raw = serde_json::from_value(raw).unwrap_or_default();
        Ok(doc)
    }
}

fn classify_token(name: &str, _value: &str) -> TokenType {
    let lower = name.to_lowercase();
    if lower.contains("color") || lower.contains("bg") || lower.contains("foreground") {
        TokenType::Color
    } else if lower.contains("font") || lower.contains("text") || lower.contains("weight") || lower.contains("line-height") {
        TokenType::Typography
    } else if lower.contains("space") || lower.contains("gap") || lower.contains("padding") || lower.contains("margin") {
        TokenType::Spacing
    } else if lower.contains("shadow") || lower.contains("elevation") {
        TokenType::Shadow
    } else if lower.contains("radius") || lower.contains("corner") {
        TokenType::Radius
    } else if lower.contains("breakpoint") {
        TokenType::Breakpoint
    } else {
        TokenType::Custom
    }
}
