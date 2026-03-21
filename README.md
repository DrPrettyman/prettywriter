# PrettyWriter

A distraction-free writing app for macOS. Dark typewriter aesthetic, local SQLite storage, hierarchical categories, freeform tags.

Built with Tauri v2, Svelte 5, and Rust.

![License](https://img.shields.io/badge/license-MIT-blue)

## Features

- **Distraction-free editor** — plain textarea, JetBrains Mono, black background, green caret. Nothing else.
- **Auto-save** — 800ms debounce. Also saves on document switch and window close.
- **Categories** — hierarchical tree (e.g. `poems/2026/March`). One category per document.
- **Tags** — freeform, any number per document.
- **Three sidebar views** — browse by Recent, Category, or Tags.
- **Import** — drag in `.txt` and `.md` files via File menu (⌘I) or CLI. Title extracted from `# heading` or filename. File creation date preserved.
- **Configurable storage** — move your database anywhere via File > Change Database Location.
- **CLI** — `pw` command for terminal-based access to your writing database.

## Screenshots

*Coming soon.*

## Install

### Prerequisites

- [Node.js](https://nodejs.org/) (v18+)
- [Rust](https://rustup.rs/) (stable)
- Xcode Command Line Tools (`xcode-select --install`)

### Development

```bash
git clone https://github.com/YOUR_USERNAME/prettywriter.git
cd prettywriter
npm install
npm run tauri dev
```

### Production build

```bash
npm run tauri build
```

The `.app` bundle will be in `src-tauri/target/release/bundle/`.

## CLI

The `pw` command lets you manage your writing database from the terminal.

```bash
# Build
cd src-tauri && cargo build --bin pw --release

# Add to PATH (optional)
cp target/release/pw /usr/local/bin/
```

### Usage

```
pw find                             List all documents
pw find "love poem"                 Search by title
pw find --tag draft                 Filter by tag
pw read 3                           Print document to stdout
pw categories                       Show category tree
pw tags                             List tags with counts
pw edit 3 --title "New Title"       Rename a document
pw edit 3 --add-tag draft           Add a tag
pw edit 3 --remove-tag old          Remove a tag
pw edit 3 --category poems/2026     Set category
pw edit 3 --clear-category          Remove category
pw import *.md                      Import text files
pw import --category journal *.txt  Import with category
pw import --tag new notes/*.md      Import with tag
```

Global option: `--db-dir <path>` to override database location.

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop framework | [Tauri v2](https://v2.tauri.app/) |
| Backend | Rust, [rusqlite](https://github.com/rusqlite/rusqlite) (bundled SQLite) |
| Frontend | [Svelte 5](https://svelte.dev/), TypeScript, [Vite](https://vitejs.dev/) |
| CLI | [clap](https://github.com/clap-rs/clap) |
| Font | [JetBrains Mono](https://www.jetbrains.com/lp/mono/) (bundled) |

## Project Structure

```
prettywriter/
├── src/                    # Svelte frontend
│   ├── App.svelte          # Root layout
│   ├── lib/                # Types, API wrappers, stores, utils
│   └── components/         # Sidebar, Editor, StatusBar, etc.
├── src-tauri/              # Rust backend
│   └── src/
│       ├── lib.rs          # Tauri setup, menu, import handler
│       ├── db.rs           # SQLite init, migrations, relocate
│       ├── config.rs       # Configurable DB path
│       ├── commands/       # Tauri IPC commands
│       └── bin/cli.rs      # `pw` CLI
└── CLAUDE.md               # Detailed design doc
```

## Design Principles

- **Minimal** — no UI libraries, no frameworks beyond Svelte, no unnecessary abstractions.
- **Local-first** — everything in a single SQLite file. No accounts, no cloud, no telemetry.
- **Keyboard-friendly** — ⌘B toggle sidebar, ⌘I import, Escape to deselect, Tab inserts spaces.
- **Terminal-native** — the CLI is a first-class citizen, not an afterthought.

## License

MIT
