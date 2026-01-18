# WayCast

**WayCast** - мощный ассистент на базе LLM для Linux Wayland, который позволяет обрабатывать текст из любого приложения с помощью глобальных горячих клавиш.

## 🚀 Возможности

- **Глобальные горячие клавиши** - работают в любом приложении
- **Контекстная обработка** - автоматический захват выделенного текста, буфера обмена и содержимого файлов
- **Локальная LLM** - интеграция с Ollama для приватности
- **Гибкие шаблоны** - используйте Tera templates для создания промптов
- **Различные действия вывода** - замена текста, добавление, копирование в буфер или уведомления

## 📋 Требования

### Системные зависимости

```bash
# Arch Linux
sudo pacman -S gtk4 libadwaita

# Для инъекции ввода (выберите один):
sudo pacman -S ydotool  # Рекомендуется
# или
sudo pacman -S wtype
```

### Ollama

```bash
# Установка Ollama
curl -fsSL https://ollama.com/install.sh | sh

# Запуск Ollama
ollama serve

# Загрузка модели (например, llama2)
ollama pull llama2
```

## 🔧 Установка

```bash
# Клонировать репозиторий
cd /home/indie/Documents/Projects/WayCast

# Собрать проект
cargo build --release

# Установить (опционально)
sudo cp target/release/waycast /usr/local/bin/
```

## 🎯 Использование

### Запуск

```bash
# Запустить приложение
cargo run --release

# Или если установлено
waycast
```

### Настройка ydotool (если используется)

```bash
# Запустить демон ydotoold (требуется для работы ydotool)
sudo ydotoold &

# Или использовать helper script
./start-ydotoold.sh

# Проверить, что демон запущен
pgrep ydotoold
```

### 🪟 Интеграция с Window Managers (Niri, Hyprland, Sway)

Вы можете использовать флаги CLI для прямой привязки шорткатов в конфиге вашего WM, без использования демона waycast.

**Niri (`~/.config/niri/config.kdl`):**
```kdl
bind "Mod+Shift+T" { spawn "waycast" "--translate"; }
bind "Mod+Shift+G" { spawn "waycast" "--grammar-fix"; }
bind "Mod+Shift+S" { spawn "waycast" "--summarize"; }
bind "Mod+Shift+E" { spawn "waycast" "--explain-code"; }
```

**Hyprland (`~/.config/hypr/hyprland.conf`):**
```conf
bind = SUPER SHIFT, T, exec, waycast --translate
bind = SUPER SHIFT, G, exec, waycast --grammar-fix
bind = SUPER SHIFT, S, exec, waycast --summarize
bind = SUPER SHIFT, E, exec, waycast --explain-code
```

**Sway/I3 (`~/.config/sway/config`):**
```config
bindsym $mod+Shift+t exec waycast --translate
bindsym $mod+Shift+g exec waycast --grammar-fix
bindsym $mod+Shift+s exec waycast --summarize
bindsym $mod+Shift+e exec waycast --explain-code
```

### Горячие клавиши по умолчанию

- **Super+Shift+T** - Переводчик (переводит выделенный текст на английский)
- **Super+Shift+S** - Суммаризатор (создает краткое содержание)
- **Super+Shift+G** - Исправление грамматики
- **Super+Shift+E** - Объяснение кода

### Пример использования

1. Выделите текст в любом приложении
2. Нажмите горячую клавишу (например, Super+Shift+T)
3. Приложение автоматически:
   - Скопирует выделенный текст (Ctrl+C)
   - Отправит его в LLM с соответствующим промптом
   - Вставит результат обратно (Ctrl+V)

## ⚙️ Конфигурация

Конфигурационные файлы находятся в `~/.config/waycast/`:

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
model = "codellama"  # Переопределение модели
enabled = true
```

### Шаблоны промптов

Доступные переменные в шаблонах:

- `{{ selection }}` - выделенный текст
- `{{ clipboard }}` - содержимое буфера обмена
- `{{ file_contents }}` - содержимое файлов (если пути в буфере)

Пример с условиями:

```jinja2
{% if selection %}
Process this text: {{ selection }}
{% else %}
No text selected
{% endif %}
```

## 🏗️ Архитектура

```
WayCast
├── system/          # Системная интеграция (Wayland, D-Bus)
│   ├── shortcuts    # Глобальные горячие клавиши (ashpd)
│   ├── clipboard    # Работа с буфером обмена (arboard)
│   └── input        # Инъекция ввода (ydotool/wtype)
├── llm/             # Интеграция с LLM
│   ├── client       # Ollama API клиент
│   └── prompt       # Движок шаблонов (Tera)
├── pipeline/        # Основная логика
│   ├── context      # Захват контекста
│   └── executor     # Выполнение шорткатов
└── config/          # Конфигурация
    ├── settings     # Настройки приложения
    └── shortcuts    # Конфигурация шорткатов
```

## 🐛 Отладка

```bash
# Запуск с подробным логированием
RUST_LOG=debug cargo run

# Проверка соединения с Ollama
curl http://localhost:11434/api/tags

# Проверка ydotool
ydotool key 29:1 29:0  # Должно нажать Ctrl
```

## 📝 Создание собственных шорткатов

1. Отредактируйте `~/.config/waycast/shortcuts.toml`
2. Добавьте новый шорткат:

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

3. Перезапустите WayCast

## 📝 Логирование

WayCast автоматически пишет логи в файл:
- **Путь**: `~/.local/share/waycast/logs/waycast.log.YYYY-MM-DD` (ежедневная ротация)
- **Уровень**: `DEBUG` (все детали)
- **Консоль**: `INFO` (только основная информация)

Если что-то не работает, проверьте лог-файл:
```bash
tail -f ~/.local/share/waycast/logs/waycast.log.$(date +%F)
```

## 🔒 Приватность

- Все обработка происходит локально через Ollama
- Никакие данные не отправляются в облако
- Полный контроль над моделями и данными

## 📄 Лицензия

MIT

## 🤝 Вклад

Приветствуются pull requests и issue reports!
