use anyhow::Result;
use std::process::Command;
use tokio::time::{sleep, Duration};
use tracing::{debug, warn};

/// Manages input injection via various methods
/// Note: libei bindings are not yet stable in Rust, so we use fallback methods
pub struct InputInjector;

impl InputInjector {
    pub fn new() -> Self {
        Self
    }

    /// Send Ctrl+C to copy selected text
    pub async fn send_copy(&self) -> Result<()> {
        debug!("Sending Ctrl+C");
        self.send_key_combo(&["Control_L", "c"]).await
    }

    /// Send Ctrl+V to paste text
    pub async fn send_paste(&self) -> Result<()> {
        debug!("Sending Ctrl+V");
        self.send_key_combo(&["Control_L", "v"]).await
    }

    /// Send Ctrl+X to cut text
    pub async fn send_cut(&self) -> Result<()> {
        debug!("Sending Ctrl+X");
        self.send_key_combo(&["Control_L", "x"]).await
    }

    /// Send a key combination using available tools
    async fn send_key_combo(&self, keys: &[&str]) -> Result<()> {
        // Try different methods in order of preference
        
        // Method 1: Try ydotool (if available)
        if self.try_ydotool(keys).await.is_ok() {
            return Ok(());
        }

        // Method 2: Try wtype (if available)
        if self.try_wtype(keys).await.is_ok() {
            return Ok(());
        }

        // Method 3: Try dotool (if available)
        if self.try_dotool(keys).await.is_ok() {
            return Ok(());
        }

        warn!("No input injection tool available. Please install ydotool, wtype, or dotool.");
        anyhow::bail!("No input injection method available")
    }

    /// Try using ydotool
    async fn try_ydotool(&self, keys: &[&str]) -> Result<()> {
        let mut cmd_args: Vec<String> = vec![
            "key".to_string(),
            "-d".to_string(), "50".to_string() // 50ms delay between keys
        ];
        
        for key in keys {
            cmd_args.push(format!("{}:1", self.map_key_to_ydotool(key)));
        }
        for key in keys.iter().rev() {
            cmd_args.push(format!("{}:0", self.map_key_to_ydotool(key)));
        }

        let output = Command::new("ydotool")
            .args(&cmd_args)
            .output()?;

        if output.status.success() {
            sleep(Duration::from_millis(50)).await;
            Ok(())
        } else {
            anyhow::bail!("ydotool failed")
        }
    }

    /// Try using wtype
    async fn try_wtype(&self, keys: &[&str]) -> Result<()> {
        let mut args = vec!["-M"];
        for key in keys {
            args.push(self.map_key_to_wtype(key));
        }
        args.push("-m");
        for key in keys.iter().rev() {
            args.push(self.map_key_to_wtype(key));
        }

        let output = Command::new("wtype")
            .args(&args)
            .output()?;

        if output.status.success() {
            sleep(Duration::from_millis(50)).await;
            Ok(())
        } else {
            anyhow::bail!("wtype failed")
        }
    }

    /// Try using dotool
    async fn try_dotool(&self, keys: &[&str]) -> Result<()> {
        let mut input = String::new();
        for key in keys {
            input.push_str(&format!("keydown {}\n", self.map_key_to_dotool(key)));
        }
        for key in keys.iter().rev() {
            input.push_str(&format!("keyup {}\n", self.map_key_to_dotool(key)));
        }

        let output = Command::new("dotool")
            .arg("-")
            .arg(&input)
            .output()?;

        if output.status.success() {
            sleep(Duration::from_millis(50)).await;
            Ok(())
        } else {
            anyhow::bail!("dotool failed")
        }
    }

    /// Map key names to ydotool format
    fn map_key_to_ydotool<'a>(&self, key: &'a str) -> &'a str {
        match key {
            "Control_L" => "KEY_LEFTCTRL",
            "c" => "KEY_C",
            "v" => "KEY_V",
            "x" => "KEY_X",
            _ => key,
        }
    }

    /// Map key names to wtype format
    fn map_key_to_wtype<'a>(&self, key: &'a str) -> &'a str {
        match key {
            "Control_L" => "ctrl",
            _ => key,
        }
    }

    /// Map key names to dotool format
    fn map_key_to_dotool<'a>(&self, key: &'a str) -> &'a str {
        match key {
            "Control_L" => "leftctrl",
            "c" => "c",
            "v" => "v",
            "x" => "x",
            _ => key,
        }
    }

    /// Type text character by character
    pub async fn type_text(&self, text: &str) -> Result<()> {
        debug!("Typing text: {}", text);
        
        // Try wtype first (best for typing text)
        if let Ok(output) = Command::new("wtype")
            .arg(text)
            .output()
        {
            if output.status.success() {
                return Ok(());
            }
        }

        // Fallback to ydotool
        if let Ok(output) = Command::new("ydotool")
            .arg("type")
            .arg(text)
            .output()
        {
            if output.status.success() {
                return Ok(());
            }
        }

        warn!("Could not type text - no tool available");
        anyhow::bail!("No text typing method available")
    }
}

impl Default for InputInjector {
    fn default() -> Self {
        Self::new()
    }
}
