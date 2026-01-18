use super::settings::{AppSettings, OutputAction};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Configuration for a single shortcut
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutConfig {
    /// Unique identifier (derived from filename, skipped in file)
    #[serde(skip)]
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
    #[serde(default = "default_output_action")]
    pub output_action: OutputAction,
    
    /// Model override (optional)
    pub model: Option<String>,
    
    /// Enabled flag
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_output_action() -> OutputAction {
    OutputAction::Notify
}

fn default_enabled() -> bool {
    true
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
#[derive(Debug, Clone, Default)]
pub struct ShortcutsConfig {
    pub shortcuts: Vec<ShortcutConfig>,
}

impl ShortcutsConfig {
    /// Load shortcuts from directory or create defaults
    pub fn load() -> Result<Self> {
        let config_dir = Self::shortcuts_dir()?;
        
        if config_dir.exists() {
            let mut shortcuts = Vec::new();
            
            // Read all .toml files in the directory
            for entry in fs::read_dir(&config_dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.is_file() && path.extension().map_or(false, |ext| ext == "toml") {
                    // Load individual shortcut
                    match Self::load_shortcut(&path) {
                        Ok(shortcut) => shortcuts.push(shortcut),
                        Err(e) => eprintln!("Failed to load shortcut from {:?}: {}", path, e),
                    }
                }
            }
            
            Ok(ShortcutsConfig { shortcuts })
        } else {
            // Create default shortcuts
            let config = Self::default_shortcuts();
            config.save_all()?;
            Ok(config)
        }
    }

    /// Load a single shortcut from a path
    fn load_shortcut(path: &Path) -> Result<ShortcutConfig> {
        let content = fs::read_to_string(path)?;
        let mut config: ShortcutConfig = toml::from_str(&content)?;
        
        // Set ID from filename (without extension)
        if let Some(stem) = path.file_stem() {
            config.id = stem.to_string_lossy().to_string();
        }
        
        Ok(config)
    }

    /// Save all shortcuts to individual files
    pub fn save_all(&self) -> Result<()> {
        let config_dir = Self::shortcuts_dir()?;
        
        // Ensure directory exists
        fs::create_dir_all(&config_dir)?;
        
        for shortcut in &self.shortcuts {
            let file_path = config_dir.join(format!("{}.toml", shortcut.id));
            let content = toml::to_string_pretty(shortcut)?;
            fs::write(file_path, content)?;
        }
        
        Ok(())
    }

    /// Get shortcuts directory path
    fn shortcuts_dir() -> Result<PathBuf> {
        let config_dir = AppSettings::config_dir()?;
        Ok(config_dir.join("shortcuts"))
    }

    /// Create default shortcuts
    fn default_shortcuts() -> Self {
        let shortcuts = vec![
            ShortcutConfig {
                id: "translator".to_string(),
                name: "Translator".to_string(),
                description: "Translate selected text to English".to_string(),
                key_binding: "<Super><Shift>t".to_string(),
                prompt_template: "Translate the following text to English. Only output the translation, nothing else:\n\n{input}".to_string(),
                output_action: OutputAction::Notify,
                model: None,
                enabled: true,
            },
            ShortcutConfig {
                id: "summarizer".to_string(),
                name: "Summarizer".to_string(),
                description: "Summarize selected text".to_string(),
                key_binding: "<Super><Shift>s".to_string(),
                prompt_template: "Summarize the following text concisely:\n\n{input}".to_string(),
                output_action: OutputAction::Notify,
                model: None,
                enabled: true,
            },
            ShortcutConfig {
                id: "grammar_fix".to_string(),
                name: "Grammar Fix".to_string(),
                description: "Fix grammar and spelling".to_string(),
                key_binding: "<Super><Shift>g".to_string(),
                prompt_template: "Fix grammar and spelling in the following text. Only output the corrected text:\n\n{input}".to_string(),
                output_action: OutputAction::Notify,
                model: None,
                enabled: true,
            },
            ShortcutConfig {
                id: "explain_code".to_string(),
                name: "Explain Code".to_string(),
                description: "Explain selected code".to_string(),
                key_binding: "<Super><Shift>e".to_string(),
                prompt_template: "Explain what this code does:\n\n```\n{input}\n```".to_string(),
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

    /// Remove a shortcut by ID (also deletes file)
    pub fn remove_shortcut(&mut self, id: &str) -> Result<()> {
        self.shortcuts.retain(|s| s.id != id);
        
        let config_dir = Self::shortcuts_dir()?;
        let file_path = config_dir.join(format!("{}.toml", id));
        if file_path.exists() {
            fs::remove_file(file_path)?;
        }
        
        Ok(())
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
