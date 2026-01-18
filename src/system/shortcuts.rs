use anyhow::Result;
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use ashpd::desktop::Session;
use ashpd::WindowIdentifier;
use futures::StreamExt;
use std::collections::HashMap;
use tracing::{info, warn};

/// Callback type for shortcut activation
pub type ShortcutCallback = Box<dyn Fn(String) + Send + Sync>;

/// Manages global shortcuts via XDG Desktop Portal
pub struct ShortcutManager<'a> {
    shortcuts: GlobalShortcuts<'a>,
    session: Option<Session<'a, GlobalShortcuts<'a>>>,
    callbacks: HashMap<String, ShortcutCallback>,
}

impl<'a> ShortcutManager<'a> {
    /// Create a new shortcut manager
    pub async fn new() -> Result<Self> {
        let shortcuts = GlobalShortcuts::new().await?;
        
        Ok(Self {
            shortcuts,
            session: None,
            callbacks: HashMap::new(),
        })
    }

    /// Register a new global shortcut
    pub async fn register_shortcut(
        &mut self,
        id: &str,
        description: &str,
        preferred_trigger: &str,
        callback: ShortcutCallback,
    ) -> Result<()> {
        let shortcut = NewShortcut::new(id, description)
            .preferred_trigger(preferred_trigger);

        // Create session if not exists
        if self.session.is_none() {
            self.session = Some(self.shortcuts.create_session().await?);
        }

        // Bind the shortcut
        if let Some(session) = &self.session {
            self.shortcuts
                .bind_shortcuts(session, &[shortcut], &WindowIdentifier::default())
                .await?;
        }

        info!(
            "Registered shortcut '{}' with trigger '{}'",
            id, preferred_trigger
        );

        // Store callback
        self.callbacks.insert(id.to_string(), callback);

        Ok(())
    }

    /// Start listening for shortcut activations
    pub async fn listen(&mut self) -> Result<()> {
        info!("Starting shortcut listener...");

        let mut stream = self.shortcuts.receive_activated().await?;

        while let Some(activated) = stream.next().await {
            let shortcut_id = activated.shortcut_id();
            info!("Shortcut activated: {}", shortcut_id);

            if let Some(callback) = self.callbacks.get(shortcut_id) {
                callback(shortcut_id.to_string());
            } else {
                warn!("No callback registered for shortcut: {}", shortcut_id);
            }
        }

        Ok(())
    }

    /// List all registered shortcuts
    pub fn list_shortcuts(&self) -> Vec<String> {
        self.callbacks.keys().cloned().collect()
    }
}
