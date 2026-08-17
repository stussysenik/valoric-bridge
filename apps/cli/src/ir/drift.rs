use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Severity {
    Missing,
    Mismatch,
    Orphaned,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Missing => write!(f, "MISSING"),
            Severity::Mismatch => write!(f, "MISMATCH"),
            Severity::Orphaned => write!(f, "ORPHANED"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftItem {
    pub token_name: String,
    pub expected_value: Option<String>,
    pub actual_value: Option<String>,
    pub file: Option<String>,
    pub severity: Severity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftReport {
    pub project: String,
    pub codebase_path: String,
    pub total_tokens: usize,
    pub matched: usize,
    pub drift_items: Vec<DriftItem>,
    pub fidelity_score: u8,
    pub generated_at: String,
}

impl DriftReport {
    pub fn new(project: &str, codebase_path: &str) -> Self {
        Self {
            project: project.to_string(),
            codebase_path: codebase_path.to_string(),
            total_tokens: 0,
            matched: 0,
            drift_items: Vec::new(),
            fidelity_score: 100,
            generated_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn missing_count(&self) -> usize {
        self.drift_items.iter().filter(|d| d.severity == Severity::Missing).count()
    }

    pub fn mismatch_count(&self) -> usize {
        self.drift_items.iter().filter(|d| d.severity == Severity::Mismatch).count()
    }

    pub fn orphaned_count(&self) -> usize {
        self.drift_items.iter().filter(|d| d.severity == Severity::Orphaned).count()
    }
}
