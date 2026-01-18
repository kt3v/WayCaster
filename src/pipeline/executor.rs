use crate::config::{OutputAction, ShortcutConfig};
use crate::llm::{LlmClient, PromptEngine};
use crate::pipeline::ContextCapture;
use anyhow::Result;
use tracing::{error, info};

/// Executes shortcuts by orchestrating the full pipeline
pub struct ShortcutExecutor {
    context_capture: ContextCapture,
    prompt_engine: PromptEngine,
    llm_client: LlmClient,
}

impl ShortcutExecutor {
    pub fn new(llm_client: LlmClient) -> Result<Self> {
        Ok(Self {
            context_capture: ContextCapture::new()?,
            prompt_engine: PromptEngine::new(),
            llm_client,
        })
    }

    /// Execute a shortcut
    pub async fn execute(&mut self, shortcut: &ShortcutConfig) -> Result<()> {
        info!("Executing shortcut: {}", shortcut.name);

        // Step 1: Capture context
        let context = self.context_capture.capture().await?;

        // Step 2: Render prompt template
        let prompt = self
            .prompt_engine
            .render(&shortcut.prompt_template, &context)?;

        info!("Generated prompt ({} chars)", prompt.len());

        // Step 3: Send to LLM
        let model = shortcut.model.as_deref();
        let response = self.llm_client.generate(&prompt, model).await?;

        info!("Received response ({} chars)", response.len());

        // Step 4: Handle output based on action
        self.handle_output(&response, &shortcut.output_action)
            .await?;

        Ok(())
    }

    /// Handle output based on the configured action
    async fn handle_output(&mut self, text: &str, action: &OutputAction) -> Result<()> {
        match action {
            OutputAction::Replace => {
                info!("Replacing selection with response");
                
                // Write to clipboard
                self.context_capture
                    .clipboard_mut()
                    .write_text(text)?;

                // Paste
                self.context_capture
                    .input()
                    .send_paste()
                    .await?;
            }

            OutputAction::Append => {
                info!("Appending response to selection");
                
                // Get current selection
                let current = self.context_capture
                    .clipboard_mut()
                    .read_text()
                    .unwrap_or_default();

                // Append response
                let combined = format!("{}\n{}", current, text);

                // Write to clipboard
                self.context_capture
                    .clipboard_mut()
                    .write_text(&combined)?;

                // Paste
                self.context_capture
                    .input()
                    .send_paste()
                    .await?;
            }

            OutputAction::Clipboard => {
                info!("Copying response to clipboard");
                
                self.context_capture
                    .clipboard_mut()
                    .write_text(text)?;
            }

            OutputAction::Notify => {
                info!("Showing response in notification");
                
                // For now, just copy to clipboard
                // TODO: Implement actual notification UI
                self.context_capture
                    .clipboard_mut()
                    .write_text(text)?;
                
                println!("Response:\n{}", text);
            }
        }

        Ok(())
    }

    /// Execute with streaming (for future UI updates)
    pub async fn execute_streaming(&mut self, shortcut: &ShortcutConfig) -> Result<String> {
        info!("Executing shortcut with streaming: {}", shortcut.name);

        // Capture context
        let context = self.context_capture.capture().await?;

        // Render prompt
        let prompt = self
            .prompt_engine
            .render(&shortcut.prompt_template, &context)?;

        // Stream response
        let model = shortcut.model.as_deref();
        let mut stream = self.llm_client.generate_stream(&prompt, model).await?;

        let mut full_response = String::new();

        use tokio_stream::StreamExt;
        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    full_response.push_str(&chunk.text);
                    
                    if chunk.is_complete {
                        break;
                    }
                }
                Err(e) => {
                    error!("Stream error: {}", e);
                    break;
                }
            }
        }

        // Handle output
        self.handle_output(&full_response, &shortcut.output_action)
            .await?;

        Ok(full_response)
    }
}
