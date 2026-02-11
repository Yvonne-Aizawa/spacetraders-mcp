use std::collections::HashSet;
use std::path::Path;

use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub tools: ToolSettings,
}

#[derive(Debug, Deserialize)]
pub struct ToolSettings {
    /// "allow" = only these tools are permitted (whitelist)
    /// "deny"  = all tools except these are permitted (blacklist)
    #[serde(default = "default_mode")]
    pub mode: String,
    /// Tool names for the allow/deny list
    #[serde(default)]
    pub list: Vec<String>,
}

fn default_mode() -> String {
    "deny".into()
}

impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            mode: default_mode(),
            list: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self {
                tools: ToolSettings::default(),
            });
        }
        let content = std::fs::read_to_string(path)?;
        let settings: Settings = serde_json::from_str(&content)?;
        Ok(settings)
    }

    /// Check if a tool name is allowed by the current settings.
    pub fn is_tool_allowed(&self, name: &str) -> bool {
        let in_list = self.tools.list.iter().any(|n| n == name);
        match self.tools.mode.as_str() {
            "allow" => in_list,
            "deny" => !in_list,
            _ => true,
        }
    }

    /// Return a set of denied tool names for runtime enforcement.
    pub fn denied_tool_names(&self) -> HashSet<String> {
        match self.tools.mode.as_str() {
            "deny" => self.tools.list.iter().cloned().collect(),
            // For allow mode, we can't enumerate all denied tools,
            // but the AI won't see them anyway. Return empty set.
            _ => HashSet::new(),
        }
    }
}
