use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Ollama API endpoint
    pub ollama_url: String,
    
    /// Default model to use
    pub default_model: String,
    
    /// Request timeout in seconds
    pub timeout_seconds: u64,
    
    /// Show notifications
    pub show_notifications: bool,
    
    /// Auto-start on login
    pub autostart: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ollama_url: "http://localhost:11434".to_string(),
            default_model: "llama2".to_string(),
            timeout_seconds: 30,
            show_notifications: true,
            autostart: false,
        }
    }
}

impl AppSettings {
    /// Load settings from file or create default
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let settings: AppSettings = toml::from_str(&content)?;
            Ok(settings)
        } else {
            // Create default settings
            let settings = Self::default();
            settings.save()?;
            Ok(settings)
        }
    }

    /// Save settings to file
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
        let proj_dirs = ProjectDirs::from("com", "waycaster", "Waycaster")
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;
        
        let config_dir = proj_dirs.config_dir();
        Ok(config_dir.join("settings.toml"))
    }

    /// Get config directory
    pub fn config_dir() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "waycaster", "Waycaster")
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;
        
        Ok(proj_dirs.config_dir().to_path_buf())
    }
}

/// Output action for shortcut results
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum OutputAction {
    /// Replace selected text
    Replace,
    
    /// Append after selected text
    Append,
    
    /// Copy to clipboard only
    Clipboard,
    
    /// Show in notification (and copy to clipboard)
    Notify,
}

impl Default for OutputAction {
    fn default() -> Self {
        Self::Notify
    }
}
