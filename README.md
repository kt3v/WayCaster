# Waycaster

**Waycaster** is a powerful LLM-based assistant for Linux Wayland that allows you to process text from any application using global hotkeys.

## 🚀 Features

- **Global Hotkeys** - Works in any application
- **Context Awareness** - Automatically captures selected text, clipboard content, and file contents
- **Local LLM** - Integration with Ollama for privacy
- **Flexible Templates** - Use Tera templates to create prompts
- **Various Output Actions** - Replace text, append, copy to clipboard, or show notifications

## 📋 Requirements

### System Dependencies

```bash
# Arch Linux
sudo pacman -S gtk4 libadwaita

# For input injection (choose one):
sudo pacman -S ydotool  # Recommended
# or
sudo pacman -S wtype
```

### Ollama

```bash
# Install Ollama
curl -fsSL https://ollama.com/install.sh | sh

# Start Ollama
ollama serve

# Pull a model (e.g., llama2)
ollama pull llama2
```

## 🔧 Installation

The application is available as an AppImage on the releases page.

### Build from Source

```bash
# Clone the repository
cd /home/indie/Documents/Projects/Waycaster

# Build the project
cargo build --release

# Install (optional)
sudo cp target/release/waycast /usr/local/bin/waycaster
```

## 🎯 Usage

### Running

```bash
# Run the application
cargo run --release

# Or if installed
waycaster
```

### Setting up ydotool (if used)

```bash
# Start ydotoold daemon (required for ydotool)
sudo ydotoold &

# Or use the helper script
./start-ydotoold.sh

# Check if the daemon is running
pgrep ydotoold
```

### 🪟 Window Manager Integration (Niri, Hyprland, Sway)

You can use CLI flags to bind shortcuts directly in your WM config, without using the waycaster daemon.

**Niri (`~/.config/niri/config.kdl`):**
```kdl
bind "Mod+Shift+T" { spawn "waycaster" "--translate"; }
bind "Mod+Shift+G" { spawn "waycaster" "--grammar-fix"; }
bind "Mod+Shift+S" { spawn "waycaster" "--summarize"; }
bind "Mod+Shift+E" { spawn "waycaster" "--explain-code"; }
```

**Hyprland (`~/.config/hypr/hyprland.conf`):**
```conf
bind = SUPER SHIFT, T, exec, waycaster --translate
bind = SUPER SHIFT, G, exec, waycaster --grammar-fix
bind = SUPER SHIFT, S, exec, waycaster --summarize
bind = SUPER SHIFT, E, exec, waycaster --explain-code
```

**Sway/I3 (`~/.config/sway/config`):**
```config
bindsym $mod+Shift+t exec waycaster --translate
bindsym $mod+Shift+g exec waycaster --grammar-fix
bindsym $mod+Shift+s exec waycaster --summarize
bindsym $mod+Shift+e exec waycaster --explain-code
```

### Default Hotkeys

- **Super+Shift+T** - Translator (translates selected text to English)
- **Super+Shift+S** - Summarizer (creates a summary)
- **Super+Shift+G** - Grammar Fix
- **Super+Shift+E** - Explain Code

### Usage Example

1. Select text in any application
2. Press the hotkey (e.g., Super+Shift+T)
3. The application will automatically:
   - Copy the selected text (Ctrl+C)
   - Send it to the LLM with the corresponding prompt
   - Paste the result back (Ctrl+V)

## ⚙️ Configuration

Configuration files are located in `~/.config/waycaster/`:

### settings.toml

```toml
ollama_url = "http://localhost:11434"
default_model = "llama2"
timeout_seconds = 30
show_notifications = true
autostart = false
```

### shortcuts.toml

```toml
[[shortcuts]]
id = "translator"
name = "Translator"
description = "Translate selected text to English"
key_binding = "<Super><Shift>t"
prompt_template = "Translate the following text to English. Only output the translation, nothing else:\n\n{{ selection }}"
output_action = "replace"
enabled = true

[[shortcuts]]
id = "custom"
name = "Custom Shortcut"
description = "Your custom shortcut"
key_binding = "<Super><Shift>c"
prompt_template = "Process this: {{ selection }}"
output_action = "clipboard"
model = "codellama"  # Model override
enabled = true
```

### Prompt Templates

Available variables in templates:

- `{{ selection }}` - selected text
- `{{ clipboard }}` - clipboard content
- `{{ file_contents }}` - file contents (if paths are in clipboard)

Example with conditions:

```jinja2
{% if selection %}
Process this text: {{ selection }}
{% else %}
No text selected
{% endif %}
```

## 🏗️ Architecture

```
Waycaster
├── system/          # System integration (Wayland, D-Bus)
│   ├── shortcuts    # Global hotkeys (ashpd)
│   ├── clipboard    # Clipboard handling (arboard)
│   └── input        # Input injection (ydotool/wtype)
├── llm/             # LLM integration
│   ├── client       # Ollama API client
│   └── prompt       # Template engine (Tera)
├── pipeline/        # Core logic
│   ├── context      # Context capture
│   └── executor     # Shortcut execution
└── config/          # Configuration
    ├── settings     # Application settings
    └── shortcuts    # Shortcut configuration
```

## 🐛 Debugging

```bash
# Run with verbose logging
RUST_LOG=debug cargo run

# Check Ollama connection
curl http://localhost:11434/api/tags

# Check ydotool
ydotool key 29:1 29:0  # Should press Ctrl
```

## 📝 Creating Custom Shortcuts

1. Edit `~/.config/waycaster/shortcuts.toml`
2. Add a new shortcut:

```toml
[[shortcuts]]
id = "my_shortcut"
name = "My Custom Shortcut"
description = "Does something cool"
key_binding = "<Super><Shift>m"
prompt_template = "Your prompt here: {{ selection }}"
output_action = "replace"  # replace, append, clipboard, notify
enabled = true
```

3. Restart Waycaster

## 📝 Logging

Waycaster automatically writes logs to a file:
- **Path**: `~/.local/share/waycaster/logs/waycaster.log.YYYY-MM-DD` (daily rotation)
- **Level**: `DEBUG` (all details)
- **Console**: `INFO` (main information only)

If something doesn't work, check the log file:
```bash
tail -f ~/.local/share/waycaster/logs/waycaster.log.$(date +%F)
```

## 🔒 Privacy

- All processing happens locally via Ollama
- No data is sent to the cloud
- Full control over models and data

## 📄 License

MIT

## 🤝 Contribution

Pull requests and issue reports are welcome!
