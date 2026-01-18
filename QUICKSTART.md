# WayCast - Быстрый старт

## 1. Запустите Ollama

```bash
# В отдельном терминале
ollama serve

# В другом терминале загрузите модель
ollama pull llama2
```

## 2. Запустите ydotoold

```bash
# Запустить демон (нужен для инъекции ввода)
sudo ydotoold &
```

## 3. Протестируйте подключение

```bash
cd /home/indie/Documents/Projects/WayCast
./target/release/waycast test
```

## 4. Запустите WayCast

```bash
# Запустить daemon с глобальными шорткатами
./target/release/waycast daemon
```

## 5. Используйте шорткаты!

- **Super+Shift+T** - Переводчик
- **Super+Shift+G** - Исправление грамматики  
- **Super+Shift+S** - Суммаризатор
- **Super+Shift+E** - Объяснение кода

## Тестирование через CLI

Если глобальные шорткаты не работают, можно тестировать через CLI:

```bash
# Выделите текст в любом приложении, затем:
./target/release/waycast run translator

# Или с использованием новых флагов:
./target/release/waycast --translate
```

## Интеграция с Niri (WM)

Добавьте в `~/.config/niri/config.kdl`:

```kdl
bind "Mod+Shift+T" { spawn "/path/to/waycast" "--translate"; }
bind "Mod+Shift+G" { spawn "/path/to/waycast" "--grammar-fix"; }
```

## Отладка

```bash
# Проверить ydotoold
pgrep ydotoold

# Проверить Ollama
curl http://localhost:11434/api/tags

# Запустить с подробным логом
RUST_LOG=debug ./target/release/waycast daemon
```
