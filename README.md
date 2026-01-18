# Waycaster 🪄

**Your AI Sidekick for Linux**

Waycaster brings the power of AI to your fingertips. It's a small but mighty tool that lets you use Artificial Intelligence in *any* app on your computer.

Think of it as adding "AI Superpowers" to your system. Select any text, press a shortcut, and let AI do the work—translate, summarize, fix grammar, or even explain code.

## ✨ usage

Once installed, just select some text and use these magic keys:

- **Super + Shift + T** → **Translate** (English <-> Your Language)

*Note: "Super" is usually the "Windows" key on your keyboard.*

## 🚀 Getting Started

### 1. Requirements

Waycaster needs a few friends to work properly:

**1. Ollama (The Brain)**
This is the AI engine that runs on your computer.
- [Download Ollama](https://ollama.com)
- Run it: `ollama serve` (or enable the service)
- Get a brain (model): `ollama pull translategemma:4b`

**2. System Dependencies (The Logic)**
You'll need a couple of standard Linux tools.

*   **For Ubuntu/Debian/Mint:**
    ```bash
    sudo apt install libgtk-4-dev libadwaita-1-dev ydotool
    ```

*   **For Fedora:**
    ```bash
    sudo dnf install gtk4-devel libadwaita-devel ydotool
    ```

*   **For Arch Linux:**
    ```bash
    sudo pacman -S gtk4 libadwaita ydotool
    ```

### 2. Installation

**Easy Way (AppImage)**
1. Download `Waycaster-x86_64.AppImage` from the [Releases page](#).
2. Right-click -> Properties -> Permissions -> Allow executing file as program.
3. Double-click to run!

**For Developers (Build from source)**
If you love Rust 🦀:
```bash
git clone https://github.com/yourusername/waycaster
cd waycaster
cargo build --release
sudo cp target/release/waycaster /usr/local/bin/
```

### Pro Tips 💡

**Make an Alias (for AppImage users)**
Instead of clicking the file every time, make a command for it:
1. Move it to a bin folder: `sudo mv waycaster /usr/local/bin/`
2. Now you can just run `waycaster` in your terminal!

**Run from Terminal**
You can trigger shortcuts directly from your command line:
```bash
waycaster --shortcut translator
```
This is great for scripting or if your super key is acting up!

### 3. Setup Input (One-time)

To let Waycaster type for you (like pasting the result), it needs permission.
Run this command **once**:

```bash
# Start the helper daemon
sudo ydotoold &
```
*(Pro tip: Add this to your startup apps so you don't have to type it every time!)*

## ⚙️ Configuration

Want to customize it? Your settings live in specific folders in your home directory.

**Location:** `~/.config/waycaster/`

You can change:
- Which AI model to use (e.g., specific coding models)
- Your own custom shortcuts!
- Whether to show notifications or just copy to clipboard

Check `shortcuts.toml` in that folder to add your own magic spells! 🧙‍♂️

## ❓ Troubleshooting

**"Nothing happens when I press the keys!"**
- Is Ollama running? Try `curl http://localhost:11434`
- Is `ydotoold` running? Try running it in a terminal to see.
- Check the logs for clues: `tail -f ~/.local/share/waycaster/logs/waycaster.log.*`

## 🔒 Privacy First

Waycaster is **Local First**.
- Your text goes to Ollama on *your* machine.
- No data is sent to the internet.
- Your secrets stay yours.

---
*Built with ❤️ for the Linux community.*
