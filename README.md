# Cishoot

A fast, lightweight Windows screenshot tool written in Rust — built as a modern **Lightshot alternative** with 60fps animations, reliable clipboard copy, and multi-monitor support.

## Why Cishoot?

- **Instant 60fps overlay**: Smooth region selection and annotation tools (Pen, Line, Arrow, Rectangle, Marker, Text) across all monitors at once.
- **Reliable `Ctrl+C` & `Ctrl+S`**: Retries clipboard writes and encodes PNG + DIB so screenshots paste cleanly into Discord, WhatsApp, browsers, and editors.
- **Always highest quality**: Captures at native physical pixels (`Per-Monitor DPI Aware v2`) and saves lossless **PNG** (default), **BMP**, or 100%-quality **JPEG**.
- **Direct save**: `Ctrl+S` saves immediately to `Pictures\Cishot` (or your chosen folder) as `Screenshot.png`, `Screenshot_1.png`, `Screenshot_2.png`, ... without a confirmation dialog.
- **Global hotkey**: Works with `F1` (or any custom shortcut) via a low-level keyboard hook + `RegisterHotKey`.
- **Clean PowerToys-style Options**: Light-themed settings window with modern File Explorer folder picker, format selector, and persistent annotation color.

## Shortcuts

| Key | Action |
|---|---|
| `F1` (configurable) | Start screenshot capture |
| `Ctrl+A` | Select entire virtual screen (all monitors) |
| `Ctrl+C` / `Enter` | Copy selection to clipboard |
| `Ctrl+S` | Save selection directly to folder |
| `Ctrl+Z` | Undo last annotation |
| `Esc` | Close color picker or cancel capture |

## Installation

1. Download `Cishoot-Setup-0.1.0.exe` from the [Releases](https://github.com/rodoelinah/cishoot/releases) page.
2. Run the installer and launch **Cishoot** from the Start Menu or system tray.

## Build from Source

Requires Rust (`cargo`) on Windows:

```powershell
cargo build --release
.\target\release\cishoot.exe
```

Run built-in self-test:

```powershell
.\target\release\cishoot.exe --selftest
```
