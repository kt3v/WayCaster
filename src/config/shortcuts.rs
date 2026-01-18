use super::settings::{AppSettings, OutputAction};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Configuration for a single shortcut
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutConfig {
    /// Unique identifier
    pub id: String,
    
    /// Display name
    pub name: String,
    
    /// Description
    pub description: String,
    
    /// Key binding (e.g., "<Super>t")
    pub key_binding: String,
    
    /// Prompt template
    pub prompt_template: String,
    
    /// Output action
    pub output_action: OutputAction,
    
    /// Model override (optional)
    pub model: Option<String>,
    
    /// Enabled flag
    pub enabled: bool,
}

impl ShortcutConfig {
    pub fn new(
        id: String,
        name: String,
        description: String,
        key_binding: String,
        prompt_template: String,
    ) -> Self {
        Self {
            id,
            name,
            description,
            key_binding,
            prompt_template,
            output_action: OutputAction::default(),
            model: None,
            enabled: true,
        }
    }
}

/// Collection of shortcuts
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShortcutsConfig {
    pub shortcuts: Vec<ShortcutConfig>,
}

impl ShortcutsConfig {
    /// Load shortcuts from file or create default
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: ShortcutsConfig = toml::from_str(&content)?;
            Ok(config)
        } else {
            // Create default shortcuts
            let config = Self::default_shortcuts();
            config.save()?;
            Ok(config)
        }
    }

    /// Save shortcuts to file
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        
        // Ensure parent directory exists
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = toml::to_string_pretty(self)?;
        fs::write(&config_path, content)?;
        
        Ok(())
    }

    /// Get config file path
    fn config_path() -> Result<PathBuf> {
        let config_dir = AppSettings::config_dir()?;
        Ok(config_dir.join("shortcuts.toml"))
    }

    /// Create default shortcuts
    fn default_shortcuts() -> Self {
        let shortcuts = vec![
            ShortcutConfig {
                id: "translator".to_string(),
                name: "Translator".to_string(),
                description: "Translate selected text to English".to_string(),
                key_binding: "<Super><Shift>t".to_string(),
                prompt_template: "Translate the following text to English. Only output the translation, nothing else:\n\n{{ selection }}".to_string(),
                output_action: OutputAction::Replace,
                model: None,
                enabled: true,
            },
            ShortcutConfig {
                id: "summarizer".to_string(),
                name: "Summarizer".to_string(),
                description: "Summarize selected text".to_string(),
                key_binding: "<Super><Shift>s".to_string(),
                prompt_template: "Summarize the following text concisely:\n\n{{ selection }}".to_string(),
                output_action: OutputAction::Notify,
                model: None,
                enabled: true,
            },
            ShortcutConfig {
                id: "grammar_fix".to_string(),
                name: "Grammar Fix".to_string(),
                description: "Fix grammar and spelling".to_string(),
                key_binding: "<Super><Shift>g".to_string(),
                prompt_template: "Fix grammar and spelling in the following text. Only output the corrected text:\n\n{{ selection }}".to_string(),
                output_action: OutputAction::Replace,
                model: None,
                enabled: true,
            },
            ShortcutConfig {
                id: "explain_code".to_string(),
                name: "Explain Code".to_string(),
                description: "Explain selected code".to_string(),
                key_binding: "<Super><Shift>e".to_string(),
                prompt_template: "Explain what this code does:\n\n```\n{{ selection }}\n```".to_string(),
                output_action: OutputAction::Notify,
                model: None,
                enabled: true,
            },
        ];

        Self { shortcuts }
    }

    /// Add a new shortcut
    pub fn add_shortcut(&mut self, shortcut: ShortcutConfig) {
        self.shortcuts.push(shortcut);
    }

    /// Remove a shortcut by ID
    pub fn remove_shortcut(&mut self, id: &str) {
        self.shortcuts.retain(|s| s.id != id);
    }

    /// Get shortcut by ID
    pub fn get_shortcut(&self, id: &str) -> Option<&ShortcutConfig> {
        self.shortcuts.iter().find(|s| s.id == id)
    }

    /// Get mutable shortcut by ID
    pub fn get_shortcut_mut(&mut self, id: &str) -> Option<&mut ShortcutConfig> {
        self.shortcuts.iter_mut().find(|s| s.id == id)
    }

    /// Get all enabled shortcuts
    pub fn enabled_shortcuts(&self) -> Vec<&ShortcutConfig> {
        self.shortcuts.iter().filter(|s| s.enabled).collect()
    }
}
