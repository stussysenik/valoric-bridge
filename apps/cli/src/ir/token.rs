use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TokenType {
    Color,
    Typography,
    Spacing,
    Shadow,
    Radius,
    Breakpoint,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub name: String,
    pub value: String,
    pub token_type: TokenType,
    pub category: String,
    pub reference_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenDocument {
    pub source: String,
    pub tokens: Vec<Token>,
    pub raw: HashMap<String, serde_json::Value>,
}

impl TokenDocument {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.to_string(),
            tokens: Vec::new(),
            raw: HashMap::new(),
        }
    }

    pub fn by_type(&self, token_type: &TokenType) -> Vec<&Token> {
        self.tokens.iter().filter(|t| &t.token_type == token_type).collect()
    }

    pub fn by_name(&self, name: &str) -> Option<&Token> {
        self.tokens.iter().find(|t| t.name == name)
    }
}
