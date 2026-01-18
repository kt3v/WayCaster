use anyhow::Result;
use std::collections::HashMap;
use tera::{Context, Tera};
use tracing::debug;

/// Prompt template engine using Tera
pub struct PromptEngine {
    tera: Tera,
}

impl PromptEngine {
    /// Create a new prompt engine
    pub fn new() -> Self {
        let tera = Tera::default();
        
        // Register custom filters if needed
        // tera.register_filter("custom_filter", custom_filter_fn);
        
        Self { tera }
    }

    /// Render a prompt template with context
    pub fn render(&mut self, template: &str, context: &PromptContext) -> Result<String> {
        // Support {input} syntax by replacing it with {{ input }}
        // This allows users to use simple {input} placeholder while still supporting full Tera syntax
        let template = template.replace("{input}", "{{ input }}");
        
        // Add template to Tera (using template string as name)
        let template_name = "prompt";
        self.tera.add_raw_template(template_name, &template)?;

        // Build Tera context
        let mut tera_context = Context::new();
        
        if let Some(selection) = &context.selection {
            tera_context.insert("selection", selection);
            tera_context.insert("input", selection); // Alias for {input}
        }
        
        if let Some(clipboard) = &context.clipboard {
            tera_context.insert("clipboard", clipboard);
        }
        
        if !context.file_contents.is_empty() {
            tera_context.insert("file_contents", &context.file_contents);
        }
        
        // Add custom variables
        for (key, value) in &context.custom_vars {
            tera_context.insert(key, value);
        }

        // Render
        let rendered = self.tera.render(template_name, &tera_context)?;
        
        debug!("Rendered prompt: {}", rendered);
        
        Ok(rendered)
    }

    /// Validate template syntax
    pub fn validate_template(&mut self, template: &str) -> Result<()> {
        self.tera.add_raw_template("validation", template)?;
        Ok(())
    }
}

impl Default for PromptEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Context for prompt rendering
#[derive(Debug, Clone, Default)]
pub struct PromptContext {
    /// Selected text from active window
    pub selection: Option<String>,
    
    /// Clipboard content
    pub clipboard: Option<String>,
    
    /// File contents (path -> content)
    pub file_contents: HashMap<String, String>,
    
    /// Custom variables
    pub custom_vars: HashMap<String, String>,
}

impl PromptContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_selection(mut self, selection: String) -> Self {
        self.selection = Some(selection);
        self
    }

    pub fn with_clipboard(mut self, clipboard: String) -> Self {
        self.clipboard = Some(clipboard);
        self
    }

    pub fn with_file(mut self, path: String, content: String) -> Self {
        self.file_contents.insert(path, content);
        self
    }

    pub fn with_var(mut self, key: String, value: String) -> Self {
        self.custom_vars.insert(key, value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_rendering() {
        let mut engine = PromptEngine::new();
        let context = PromptContext::new()
            .with_selection("Hello, world!".to_string());

        let template = "Translate: {{ selection }}";
        let result = engine.render(template, &context).unwrap();
        
        assert_eq!(result, "Translate: Hello, world!");
    }

    #[test]
    fn test_conditional_rendering() {
        let mut engine = PromptEngine::new();
        let context = PromptContext::new()
            .with_selection("test".to_string());

        let template = r#"
{% if selection %}
Selected: {{ selection }}
{% else %}
No selection
{% endif %}
"#;
        let result = engine.render(template, &context).unwrap();
        
        assert!(result.contains("Selected: test"));
    }

    #[test]
    fn test_input_placeholder() {
        let mut engine = PromptEngine::new();
        let context = PromptContext::new()
            .with_selection("hello input".to_string());

        // Test {input} style
        let template = "Translate {input} now.";
        let result = engine.render(template, &context).unwrap();
        
        assert_eq!(result, "Translate hello input now.");
        
        // Test {{ input }} style (should also work via simple replacement or finding the variable)
        let template2 = "Translate {{ input }} now.";
        let result2 = engine.render(template2, &context).unwrap();
        assert_eq!(result2, "Translate hello input now.");
    }
}
