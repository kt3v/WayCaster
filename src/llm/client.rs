use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio_stream::StreamExt;
use tracing::{debug, info};

/// Ollama API client
pub struct LlmClient {
    client: Client,
    base_url: String,
    default_model: String,
}

#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<OllamaOptions>,
}

#[derive(Debug, Serialize)]
struct OllamaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
    done: bool,
}

/// Response from LLM
#[derive(Debug, Clone)]
pub struct LlmResponse {
    pub text: String,
    pub is_complete: bool,
}

impl LlmClient {
    /// Create a new LLM client
    pub fn new(base_url: String, default_model: String) -> Self {
        let client = Client::new();
        
        Self {
            client,
            base_url,
            default_model,
        }
    }

    /// Generate a response from the LLM (non-streaming)
    pub async fn generate(&self, prompt: &str, model: Option<&str>) -> Result<String> {
        let model = model.unwrap_or(&self.default_model);
        
        info!("Generating response with model: {}", model);
        debug!("Prompt: {}", prompt);

        let request = OllamaRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: false,
            options: None,
        };

        let url = format!("{}/api/generate", self.base_url);
        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await?;
            anyhow::bail!("Ollama API error {}: {}", status, error_text);
        }

        let ollama_response: OllamaResponse = response.json().await?;
        
        Ok(ollama_response.response)
    }

    /// Generate a response with streaming (for real-time updates)
    pub async fn generate_stream(
        &self,
        prompt: &str,
        model: Option<&str>,
    ) -> Result<impl StreamExt<Item = Result<LlmResponse>>> {
        let model = model.unwrap_or(&self.default_model);
        
        info!("Generating streaming response with model: {}", model);

        let request = OllamaRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: true,
            options: None,
        };

        let url = format!("{}/api/generate", self.base_url);
        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await?;
            anyhow::bail!("Ollama API error {}: {}", status, error_text);
        }

        let stream = response.bytes_stream();
        let mapped_stream = tokio_stream::StreamExt::map(stream, |chunk_result| {
            let chunk = chunk_result?;
            let text = String::from_utf8_lossy(&chunk);
            
            // Parse each line as JSON
            for line in text.lines() {
                if line.is_empty() {
                    continue;
                }
                
                if let Ok(ollama_response) = serde_json::from_str::<OllamaResponse>(line) {
                    return Ok(LlmResponse {
                        text: ollama_response.response,
                        is_complete: ollama_response.done,
                    });
                }
            }
            
            Ok(LlmResponse {
                text: String::new(),
                is_complete: false,
            })
        });

        Ok(mapped_stream)
    }

    /// Test connection to Ollama
    pub async fn test_connection(&self) -> Result<bool> {
        let url = format!("{}/api/tags", self.base_url);
        let response = self.client.get(&url).send().await?;
        
        Ok(response.status().is_success())
    }

    /// List available models
    pub async fn list_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/tags", self.base_url);
        let response = self.client.get(&url).send().await?;

        #[derive(Deserialize)]
        struct TagsResponse {
            models: Vec<ModelInfo>,
        }

        #[derive(Deserialize)]
        struct ModelInfo {
            name: String,
        }

        let tags: TagsResponse = response.json().await?;
        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }
}
