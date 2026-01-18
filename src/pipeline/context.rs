use crate::llm::prompt::PromptContext;
use crate::system::{ClipboardManager, InputInjector};
use anyhow::Result;
use std::fs;
use tracing::{debug, info};

/// Captures context from the active window and system
pub struct ContextCapture {
    clipboard: ClipboardManager,
    input: InputInjector,
}

impl ContextCapture {
    pub fn new() -> Result<Self> {
        Ok(Self {
            clipboard: ClipboardManager::new()?,
            input: InputInjector::new(),
        })
    }

    /// Capture context by triggering copy and reading clipboard
    pub async fn capture(&mut self) -> Result<PromptContext> {
        info!("Capturing context...");
        
        // Send Ctrl+C to copy selection
        if let Err(e) = self.input.send_copy().await {
            debug!("Failed to send Ctrl+C: {}. Proceeding with clipboard content.", e);
        }

        // Wait for clipboard to update
        let clipboard_content = self.clipboard.wait_for_update(500).await?;
        
        debug!("Captured clipboard: {} chars", clipboard_content.len());

        let mut context = PromptContext::new()
            .with_selection(clipboard_content.clone())
            .with_clipboard(clipboard_content.clone());

        // Try to extract file paths and read their contents
        if let Ok(paths) = self.clipboard.extract_file_paths() {
            for path in paths {
                if let Ok(content) = fs::read_to_string(&path) {
                    debug!("Read file: {} ({} chars)", path, content.len());
                    context = context.with_file(path.clone(), content);
                }
            }
        }

        Ok(context)
    }

    /// Get clipboard manager reference
    pub fn clipboard_mut(&mut self) -> &mut ClipboardManager {
        &mut self.clipboard
    }

    /// Get input injector reference
    pub fn input(&self) -> &InputInjector {
        &self.input
    }
}

impl Default for ContextCapture {
    fn default() -> Self {
        Self::new().expect("Failed to create ContextCapture")
    }
}
