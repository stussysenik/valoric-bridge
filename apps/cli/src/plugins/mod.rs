pub mod svelte;
pub mod react;
pub mod vue;

use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

use crate::ir::component::ComponentLibrary;
use crate::ir::drift::DriftReport;
use crate::ir::token::TokenDocument;

pub trait CodeGenerator: Send + Sync {
    fn name(&self) -> &str;
    fn file_extension(&self) -> &str;
    fn generate_component(
        &self,
        component: &crate::ir::component::Component,
        tokens: &TokenDocument,
    ) -> Result<String>;
    fn generate_token_file(&self, tokens: &TokenDocument) -> Result<String>;
    fn generate_fix(&self, report: &DriftReport, output_dir: &Path) -> Result<Vec<String>>;
}

pub struct PluginRegistry {
    generators: HashMap<String, Box<dyn CodeGenerator>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            generators: HashMap::new(),
        }
    }

    pub fn register(&mut self, plugin: Box<dyn CodeGenerator>) {
        self.generators.insert(plugin.name().to_string(), plugin);
    }

    pub fn get(&self, name: &str) -> Option<&dyn CodeGenerator> {
        self.generators.get(name).map(|b| b.as_ref())
    }

    pub fn list(&self) -> Vec<&str> {
        self.generators.keys().map(|k| k.as_str()).collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        let mut registry = Self::new();
        registry.register(Box::new(crate::plugins::svelte::SvelteGenerator));
        registry.register(Box::new(crate::plugins::react::ReactGenerator));
        registry.register(Box::new(crate::plugins::vue::VueGenerator));
        registry
    }
}
