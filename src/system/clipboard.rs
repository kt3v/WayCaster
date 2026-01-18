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
        // Try wl-copy first for persistence on Wayland (process exit issue)
        use tracing::{debug, warn}; // Import locally or at top level

        if let Ok(mut child) = std::process::Command::new("wl-copy")
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                if stdin.write_all(text.as_bytes()).is_ok() {
                    // We drop stdin here, which closes the pipe.
                    // wl-copy should read it and then fork/background itself.
                    debug!("Successfully piped to wl-copy (persistent)");
                    
                    // Small delay to allow wl-copy to claim selection
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    
                    // VERIFICATION: Check if clipboard actually contains the text
                    // We spawn wl-paste to check (arboard might be cached or use different mechanics)
                    if let Ok(output) = std::process::Command::new("wl-paste").output() {
                         let content = String::from_utf8_lossy(&output.stdout);
                         if content.trim() == text.trim() {
                             debug!("Verified: Clipboard update successful");
                             return Ok(());
                         } else {
                             warn!("Verification failed: Clipboard content differs from written text. wl-copy path issues?");
                             debug!("Expected: '{}', Got: '{}'", text.trim(), content.trim());
                         }
                    } else {
                         warn!("Could not run wl-paste for verification");
                    }
                }
            }
        }

        warn!("wl-copy failed or not found, falling back to internal clipboard (may loose content on exit)");
        // Fallback to arboard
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
