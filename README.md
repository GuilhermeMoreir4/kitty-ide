# forja

> Terminal code editor built with Rust + Ratatui. Fast, modular, visually rich.

[![Rust](https://img.shields.io/badge/rust-1.93%2B-orange?logo=rust)](https://www.rust-lang.org)
[![Ratatui](https://img.shields.io/badge/ratatui-0.30-blueviolet)](https://ratatui.rs)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

---

## Preview

> Requires a [Nerd Font](https://www.nerdfonts.com/) for icons and powerline symbols.

### Editor + File Explorer

![Editor with file explorer](assets/screenshot-editor.png)

### Command Palette (`Ctrl+P`)

![Command palette open](assets/screenshot-palette.png)

### Terminal Integrado (`Ctrl+J`)

![Integrated terminal pane](assets/screenshot-terminal.png)

---

## Features

| Feature | Status |
|---|---|
| Open / edit / save files | ✅ Fase 1 |
| UTF-8 full support | ✅ Fase 1 |
| Line numbers | ✅ Fase 1 |
| File explorer with tree | ✅ Fase 2 |
| Command palette (`Ctrl+P`) | ✅ Fase 3 |
| Integrated terminal (PTY) | ✅ Fase 7 |
| Git status in status bar | ✅ Fase 8 |
| Command system API | 🔜 Fase 4 |
| Plugin system (JS) | 🔜 Fase 5 |
| LSP (autocomplete, hover) | 🔜 Fase 6 |
| AI integration | 🔜 Fase 9 |

---

## Installation

### Via Cargo (recommended)

```bash
git clone https://github.com/GuilhermeMoreir4/kitty-ide
cd kitty-ide
cargo install --path .
```

After that, `forja` is available globally:

```bash
forja main.rs          # open a file
forja                  # empty buffer
```

### Build from source

```bash
cargo build --release
./target/release/forja main.rs
```

**Requirements:**
- Rust 1.93+
- A terminal with [Nerd Font](https://www.nerdfonts.com/) (for icons `` `` ``)

---

## Keybindings

### Global (always available)

| Key | Action |
|---|---|
| `Ctrl+P` | Open command palette |
| `Ctrl+S` | Save file |
| `Ctrl+B` | Toggle file explorer |
| `Ctrl+J` | Toggle integrated terminal |
| `Ctrl+Q` | Quit |
| `Tab` | Cycle focus between panels |

### Editor

| Key | Action |
|---|---|
| Arrow keys | Move cursor |
| `Enter` | New line |
| `Backspace` | Delete character |
| Any character | Insert text |
| `Esc` | Move focus to explorer |

### Explorer

| Key | Action |
|---|---|
| `↑` / `k` | Move up |
| `↓` / `j` | Move down |
| `Enter` / `l` | Open file / expand folder |
| `Space` | Toggle folder expand |
| `Esc` | Return focus to editor |

### Command Palette

| Key | Action |
|---|---|
| Type | Filter commands |
| `↑` / `↓` | Navigate results |
| `Enter` | Execute command |
| `Esc` | Close |

### Terminal

| Key | Action |
|---|---|
| All keys | Forwarded to shell |
| `Tab` | Return focus to editor |

---

## Visual Design

forja is inspired by the **Oh-My-Zsh / Powerlevel10k** aesthetic:

- **Powerline arrows** `` `` between status bar segments
- **Nerd Font icons**: `` file, `` folder, `` git branch
- **Rich color palette**: dark navy editor, electric blue accents, green git status
- **Line number gutter** with current-line highlight
- **Focus-aware borders**: active panel lights up in blue

---

## Architecture

```
src/
├── main.rs              # Terminal setup + event loop (16ms poll)
├── app.rs               # App state + action dispatcher
├── input.rs             # KeyEvent → AppAction, Focus enum
├── editor/
│   ├── buffer.rs        # Vec<String> lines + UTF-8 file I/O
│   └── cursor.rs        # (row, col) position + movement
├── explorer/
│   └── tree.rs          # Directory tree with lazy expand/collapse
├── palette/
│   └── mod.rs           # Fuzzy-filtered command list
├── terminal_pane/
│   └── mod.rs           # PTY via portable-pty + vt100 parser
├── git/
│   └── mod.rs           # git status/branch via shell out
└── ui/
    └── mod.rs           # Ratatui layout + all widget renderers
```

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the full module map and extension points per phase.

---

## Roadmap

See [`PHASES.md`](PHASES.md) for the detailed 9-phase plan.

- **Fase 4** — Internal command API (`trait Command`)
- **Fase 5** — Plugin system (`~/.forja/plugins/`, JavaScript via Deno Core)
- **Fase 6** — LSP client (Python, TypeScript, Rust — autocomplete, hover, diagnostics)
- **Fase 8** — Git integration (diff, commit)
- **Fase 9** — AI provider (`trait AiProvider` — OpenAI, Anthropic, Ollama)

---

## Contributing

The project follows strict architecture rules defined in [`CLAUDE.md`](CLAUDE.md):

- Stable Rust only
- Ratatui for all UI
- Single responsibility per module
- No abstractions before 3 concrete use cases
- No features before their phase

---

Built with Rust 🦀 + Ratatui
