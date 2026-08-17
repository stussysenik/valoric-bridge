use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentProp {
    pub name: String,
    pub prop_type: String,
    pub default_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    pub name: String,
    pub variant: Option<String>,
    pub props: Vec<ComponentProp>,
    pub reference_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentLibrary {
    pub source: String,
    pub components: Vec<Component>,
}

impl ComponentLibrary {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.to_string(),
            components: Vec::new(),
        }
    }

    pub fn by_name(&self, name: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.name == name)
    }
}
