# markrush

A blazing-fast, minimal CLI markdown editor and viewer with VIM-inspired motions and code colouring that does not
give up when languages nest.

**Features:**
- ⚡ Builds in under 2 seconds
- 🎨 Code colours that follow nested languages: markdown → an html code block → `<script>` → JavaScript →
  `/** jsDoc */` → `{TypeScript types}`, and `<style>` → CSS; also JSON, shell, Rust, C, Go, Python, WAT
- 📖 A markdown viewer for the terminal (`-v`): wrapped paragraphs, nested lists, tables, quotes, coloured code
  blocks, pictures drawn in half blocks (PNG, GIF)
- 🌐 The smallest HTML (`--html`): code tokens as two-letter tags (`<rw>const</rw>`) and one small stylesheet
- ⌨️ VIM-like keybindings (normal, insert, visual, command modes)
- 📋 System clipboard integration
- 🖱️ Mouse support
- 🪶 Lightweight with zero external dependencies

## Quick Start

### Installation

```bash
cargo build --release
./target/release/md-rush
```

### Usage

```bash
# Edit a file
md-rush path/to/file.md

# View markdown rendered in the terminal (pictures too)
md-rush -v README.md
md-rush -v notes.md --width 80 --page

# The smallest HTML (--full: a whole page with the code colours)
md-rush --html notes.md --full > notes.html

# Print file as written, coloured
md-rush -p file.md

# Copy file to clipboard
md-rush -c file.md

# Open empty buffer
md-rush
```

## Editor Modes

| Mode | Activation | Purpose |
|------|-----------|---------|
| **Normal** | `Esc` | Navigation & commands |
| **Insert** | `i` | Text editing |
| **Visual** | `v` | Selection & manipulation |
| **Command** | `:` | File operations |

## Keybindings

### Navigation (Normal Mode)
- `↑ ↓ ← →` or `hjkl` — Move cursor
- `gg` — Jump to top
- `G` — Jump to bottom
- Mouse wheel — Scroll

### Editing (Insert Mode)
- `i` — Enter insert mode
- `Backspace` / `Enter` — Delete / newline
- `Esc` — Return to normal mode

### Selection (Visual Mode)
- `v` — Start visual selection
- `y` — Yank (copy)
- `p` — Paste
- Works across applications

### Commands
- `:w` — Save file
- `:q` — Quit
- `:wq` — Save and quit
- `:view` — The buffer rendered (in `less -R`, `q` comes back)
- `u` — Undo

## Tech Stack

- **Language**: Rust (core) + JavaScript (utilities)
- **Markdown and colours**: `src/md/`, a dependency-free Rust port of [spider-paint](https://github.com/Pengeszikra/Spider-Paint)'s `src/md` (the same tokens, HTML and terminal lines; `tests/parity.mjs` compares the two on spider-paint's files)
- **Terminal**: ANSI escape codes (true-color support required)
- **Input**: VIM-inspired keybindings with mouse support

## Architecture

```
src/
├── main.rs              # Command line & editor loop
├── struct.rs            # Data structures
├── ui/                  # Terminal UI rendering
├── app/                 # Editor state, keys, arguments
└── md/
    ├── highlight.rs     # Code colours: nested region lexers, the palette
    ├── markdown.rs      # Markdown blocks -> HTML / terminal lines
    └── image.rs         # PNG (own inflate) and GIF -> half-block lines
```

## Requirements

- Rust 2021 edition
- Terminal with:
  - True-color support (24-bit)
  - SGR mouse event support (1006) for mouse interactions

## Development

```bash
# Run in development mode
cargo run -- path/to/file.md

# Build release
cargo build --release

# Tests, and the same output as spider-paint's markdown reader (needs node and a spider-paint checkout)
cargo test
node tests/parity.mjs ../spider-paint
```

## License

[Add your license here]

## Contributing

Contributions welcome! Please open issues and pull requests.

For full command documentation, run:
```bash
md-rush --help
```