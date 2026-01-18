mod config;
mod llm;
mod pipeline;
mod system;

use anyhow::Result;
use clap::{Parser, Subcommand};
use config::{AppSettings, ShortcutsConfig};
use llm::LlmClient;
use pipeline::ShortcutExecutor;
use system::ShortcutManager;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info};
use tracing_subscriber::{EnvFilter, prelude::*};

#[derive(Parser)]
#[command(name = "waycaster")]
#[command(about = "Wayland LLM Assistant", long_about = None)]
struct Cli {
    /// Translate selected text to English
    #[arg(long)]
    translate: bool,

    /// Summarize selected text
    #[arg(long)]
    summarize: bool,

    /// Fix grammar and spelling
    #[arg(long)]
    grammar_fix: bool,

    /// Explain selected code
    #[arg(long)]
    explain_code: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a specific shortcut by ID
    Run {
        /// Shortcut ID to run
        shortcut_id: String,
    },
    /// List all configured shortcuts
    List,
    /// Test connection to Ollama
    Test,
    /// Start the daemon (listen for shortcuts)
    Daemon,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    let _logging_guard = {
        // Determine log directory (e.g., ~/.local/share/waycast/logs)
        let proj_dirs = directories::ProjectDirs::from("com", "waycaster", "waycaster");
        let log_dir = proj_dirs.as_ref()
            .map(|d| d.data_local_dir())
            .unwrap_or(std::path::Path::new("logs")); // Fallback to local logs dir
        let log_dir = log_dir.join("logs");

        // Create directory if it doesn't exist
        if let Err(e) = std::fs::create_dir_all(&log_dir) {
            eprintln!("Failed to create log directory: {}", e);
        }

        // Set up file appender (daily rotation)
        let file_appender = tracing_appender::rolling::daily(&log_dir, "waycaster.log");
        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        // Configure subscriber with both stdout and file logging
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(std::io::stdout)
                    .with_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(non_blocking)
                    .with_ansi(false)
                    .with_filter(EnvFilter::new("debug")) // Log everything to file
            )
            .init();
        
        info!("Logging initialized. Logs directory: {:?}", log_dir);
        guard
    };

    let cli = Cli::parse();

    // Load configuration
    let settings = AppSettings::load()?;
    let shortcuts_config = ShortcutsConfig::load()?;

    // Initialize LLM client
    let llm_client = LlmClient::new(
        settings.ollama_url.clone(),
        settings.default_model.clone(),
    );

    // Handle shortcut flags first (for WM bindings)
    if cli.translate || cli.summarize || cli.grammar_fix || cli.explain_code {
        let shortcut_id = if cli.translate {
            "translator"
        } else if cli.summarize {
            "summarizer"
        } else if cli.grammar_fix {
            "grammar_fix"
        } else {
            "explain_code"
        };

        // Find and execute shortcut
        let shortcut = shortcuts_config
            .get_shortcut(shortcut_id)
            .ok_or_else(|| anyhow::anyhow!("Shortcut '{}' not found", shortcut_id))?;

        if !shortcut.enabled {
            eprintln!("Shortcut '{}' is disabled", shortcut_id);
            std::process::exit(1);
        }

        // Test Ollama connection
        match llm_client.test_connection().await {
            Ok(true) => {},
            Ok(false) | Err(_) => {
                eprintln!("Failed to connect to Ollama at {}", settings.ollama_url);
                eprintln!("Please ensure Ollama is running: ollama serve");
                std::process::exit(1);
            }
        }

        // Execute shortcut
        let mut executor = ShortcutExecutor::new(llm_client)?;
        match executor.execute(shortcut).await {
            Ok(_) => {
                // Give time for async operations like notifications and clipboard to settle
                // Especially important for wl-copy which needs to daemonize or write
                info!("Waiting for background tasks...");
                tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;
                return Ok(());
            },
            Err(e) => {
                eprintln!("Shortcut failed: {}", e);
                std::process::exit(1);
            }
        }
    }

    match cli.command {
        Some(Commands::Test) => {
            info!("Testing connection to Ollama at {}...", settings.ollama_url);
            match llm_client.test_connection().await {
                Ok(true) => {
                    println!("Connected to Ollama");
                    
                    // List models
                    match llm_client.list_models().await {
                        Ok(models) => {
                            println!("\nAvailable models:");
                            for model in models {
                                println!("  - {}", model);
                            }
                        }
                        Err(e) => {
                            println!("Could not list models: {}", e);
                        }
                    }
                }
                Ok(false) | Err(_) => {
                    eprintln!("Failed to connect to Ollama");
                    eprintln!("Please ensure Ollama is running: ollama serve");
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::List) => {
            println!("Configured shortcuts:\n");
            for shortcut in &shortcuts_config.shortcuts {
                let status = if shortcut.enabled { "enabled" } else { "disabled" };
                println!("  [{}] {}", shortcut.id, shortcut.name);
                println!("     Description: {}", shortcut.description);
                println!("     Key binding: {}", shortcut.key_binding);
                if let Some(model) = &shortcut.model {
                    println!("     Model: {}", model);
                }
                println!("     Output: {:?}", shortcut.output_action);
                println!("     Status: {}\n", status);
            }
        }

        Some(Commands::Run { shortcut_id }) => {
            info!("Running shortcut: {}", shortcut_id);

            // Find shortcut
            let shortcut = shortcuts_config
                .get_shortcut(&shortcut_id)
                .ok_or_else(|| anyhow::anyhow!("Shortcut '{}' not found", shortcut_id))?;

            if !shortcut.enabled {
                eprintln!("Shortcut '{}' is disabled", shortcut_id);
                std::process::exit(1);
            }

            // Test Ollama connection
            match llm_client.test_connection().await {
                Ok(true) => info!("Connected to Ollama"),
                Ok(false) | Err(_) => {
                    eprintln!("Failed to connect to Ollama at {}", settings.ollama_url);
                    eprintln!("Please ensure Ollama is running: ollama serve");
                    std::process::exit(1);
                }
            }

            // Create executor and run
            let mut executor = ShortcutExecutor::new(llm_client)?;
            
            println!("Executing shortcut '{}'...", shortcut.name);
            
            match executor.execute(shortcut).await {
                Ok(_) => {
                    println!("Shortcut completed successfully");
                }
                Err(e) => {
                    eprintln!("Shortcut failed: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::Daemon) | None => {
            info!("Starting Waycaster daemon...");

            // Test connection
            info!("Testing connection to Ollama...");
            match llm_client.test_connection().await {
                Ok(true) => info!("Connected to Ollama"),
                Ok(false) | Err(_) => {
                    error!("Failed to connect to Ollama");
                    eprintln!("Error: Could not connect to Ollama at {}", settings.ollama_url);
                    eprintln!("Please ensure Ollama is running: ollama serve");
                    std::process::exit(1);
                }
            }

            // List available models
            match llm_client.list_models().await {
                Ok(models) => {
                    info!("Available models: {:?}", models);
                    if !models.iter().any(|m| m.contains(&settings.default_model)) {
                        eprintln!(
                            "Warning: Default model '{}' not found. Available models: {:?}",
                            settings.default_model, models
                        );
                    }
                }
                Err(e) => {
                    error!("Could not list models: {}", e);
                }
            }

            info!("Loaded {} shortcuts", shortcuts_config.shortcuts.len());

            // Create shortcut executor
            let executor = Arc::new(Mutex::new(ShortcutExecutor::new(llm_client)?));

            // Initialize shortcut manager
            let mut shortcut_manager = ShortcutManager::new().await?;

            // Register all enabled shortcuts
            for shortcut in shortcuts_config.enabled_shortcuts() {
                let shortcut_clone = shortcut.clone();
                let executor_clone = executor.clone();

                let callback = Box::new(move |_id: String| {
                    let shortcut = shortcut_clone.clone();
                    let executor = executor_clone.clone();

                    // Spawn async task to execute shortcut
                    tokio::spawn(async move {
                        info!("Shortcut triggered: {}", shortcut.name);

                        let mut exec = executor.lock().await;
                        match exec.execute(&shortcut).await {
                            Ok(_) => info!("Shortcut completed: {}", shortcut.name),
                            Err(e) => error!("Shortcut failed: {}", e),
                        }
                    });
                });

                shortcut_manager
                    .register_shortcut(
                        &shortcut.id,
                        &shortcut.description,
                        &shortcut.key_binding,
                        callback,
                    )
                    .await?;

                info!("Registered: {} ({})", shortcut.name, shortcut.key_binding);
            }

            println!("\nWaycaster is ready!");
            println!("\nGlobal shortcuts registered:");
            for shortcut in shortcuts_config.enabled_shortcuts() {
                println!("  - {} ({}) - {}", shortcut.id, shortcut.key_binding, shortcut.name);
            }
            println!("\nPress Ctrl+C to exit.\n");

            // Listen for shortcuts
            if let Err(e) = shortcut_manager.listen().await {
                error!("Shortcut listener error: {}", e);
            }
        }
    }

    Ok(())
}
