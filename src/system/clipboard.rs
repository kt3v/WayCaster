use anyhow::Result;
use arboard::Clipboard;
use std::time::Duration;
use tokio::time::sleep;

/// Manages clipboard operations for Wayland
pub struct ClipboardManager {
    clipboard: Clipboard,
}

impl ClipboardManager {
    /// Create a new clipboard manager
    pub fn new() -> Result<Self> {
        let clipboard = Clipboard::new()?;
        Ok(Self { clipboard })
    }

    /// Read text from clipboard
    pub fn read_text(&mut self) -> Result<String> {
        let text = self.clipboard.get_text()?;
        Ok(text)
    }

    /// Write text to clipboard
    pub fn write_text(&mut self, text: &str) -> Result<()> {
        self.clipboard.set_text(text)?;
        Ok(())
    }

    /// Wait for clipboard to update and return new content
    /// This is useful after triggering Ctrl+C
    pub async fn wait_for_update(&mut self, timeout_ms: u64) -> Result<String> {
        let initial_content = self.read_text().unwrap_or_default();
        
        let start = std::time::Instant::now();
        let timeout = Duration::from_millis(timeout_ms);
        
        loop {
            sleep(Duration::from_millis(50)).await;
            
            if let Ok(current) = self.read_text() {
                if current != initial_content {
                    return Ok(current);
                }
            }
            
            if start.elapsed() > timeout {
                // Return current content even if unchanged
                return Ok(initial_content);
            }
        }
    }

    /// Try to extract file paths from clipboard content
    pub fn extract_file_paths(&mut self) -> Result<Vec<String>> {
        let text = self.read_text()?;
        
        // Simple heuristic: lines that look like file paths
        let paths: Vec<String> = text
            .lines()
            .filter(|line| {
                line.starts_with('/') || line.starts_with("~/") || line.starts_with("file://")
            })
            .map(|s| {
                // Remove file:// prefix if present
                s.trim_start_matches("file://").to_string()
            })
            .collect();
        
        Ok(paths)
    }
}

impl Default for ClipboardManager {
    fn default() -> Self {
        Self::new().expect("Failed to initialize clipboard")
    }
}
