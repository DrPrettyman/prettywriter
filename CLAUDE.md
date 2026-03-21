# PrettyWriter

## What We're Building

PrettyWriter is a desktop writing application for macOS — a simple, elegant word processor in the spirit of iA Writer. The goal is a distraction-free writing environment with a dark typewriter aesthetic: black background, soft white monospaced text, and nothing else competing for the writer's attention.

Unlike iA Writer or other writing tools that store documents as individual text/markdown files on disk, PrettyWriter keeps all documents in a local SQLite database. Each document has a title, body, creation and update timestamps, freeform tags, and can be filed into a single category.

### The Category System

Categories are hierarchical — they form a tree structure like folders. A category can contain subcategories to any depth (e.g. `poems/2026/March/`). A document has a single optional `category_id` foreign key. Category paths are created on demand via `ensure_category_path` (e.g. "poems/2026/March" creates any missing nodes).

### The Interface

The app has three main areas:

1. **Sidebar (left, hideable):** Has a three-way toggle at the top: **Recent** (docs sorted by updated_at), **Category** (tree view with docs nested under their category, plus uncategorized at the bottom), and **Tags** (docs grouped by tag). Sidebar can be toggled with ⌘B.

2. **Main content area (centre):** Clicking a document opens it immediately — a compact **top bar** shows the title (editable inline), tags (chip input), and category (shown as a chip or "+ category" button). Below that is the full **editor** — a plain `<textarea>` styled like a typewriter: JetBrains Mono, generous line height, soft green caret. The editor auto-saves after 800ms of inactivity, flushes on document switch, and flushes on window close.

3. **Status bar (bottom, below editor only):** A slim bar showing word count, line count, and a spellcheck on/off toggle. Only visible when a document is open.

### The Aesthetic

Dark, minimal, monospace. No gradients, no shadows, no rounded corners except on small interactive elements. The look is "text editor in a dark terminal" — not "modern SaaS app." Background is `#1a1a1a`, text is `#d4d4d4` (11.4:1 contrast ratio, exceeding WCAG AAA), with a muted teal accent (`#55aa99`) for the caret and active state indicators.

### Native Menu

- **File > Import Documents… (⌘I)** — multi-file picker for `.txt`/`.md` files. Title extracted from `# heading` or filename. File creation date preserved as `created_at`. Frontend refreshes via `documents-changed` event.
- **File > Change Database Location…** — folder picker to relocate the SQLite database. Moves files, reopens connection, persists choice in `config.json`.

## Tech Stack
- **Backend:** Tauri v2, Rust, rusqlite (bundled SQLite)
- **Frontend:** Svelte 5 + TypeScript, Vite
- **Font:** JetBrains Mono (bundled .woff2)
- **CLI:** `pw` binary (clap), shares the same database
- **No additional UI libraries** — intentionally minimal

## Color Palette
| Role | Hex | Notes |
|------|-----|-------|
| Background (editor) | `#1a1a1a` | Primary surface |
| Background (sidebar) | `#222222` | Slightly lighter |
| Background (status bar) | `#111111` | Darkest |
| Text (primary) | `#d4d4d4` | 11.4:1 contrast ratio (WCAG AAA) |
| Text (secondary) | `#888888` | Dates, labels |
| Text (muted) | `#666666` | Placeholders |
| Accent | `#55aa99` | Caret, active indicators |
| Borders | `#333333` | Subtle dividers |

## Database Schema
```sql
CREATE TABLE categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    parent_id INTEGER REFERENCES categories(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE documents (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL DEFAULT 'Untitled',
    body TEXT NOT NULL DEFAULT '',
    tags TEXT NOT NULL DEFAULT '[]',  -- JSON array of strings
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```
- Adjacency list model for hierarchical categories
- Single category per document (nullable FK, ON DELETE SET NULL)
- WAL mode + foreign keys enabled
- DB location configurable via File menu; persisted in `config.json` in the default app data dir

## File Structure
```
prettywriter/
├── index.html
├── package.json
├── vite.config.ts
├── svelte.config.js
├── tsconfig.json
├── .gitignore
├── src/
│   ├── main.ts
│   ├── App.svelte              # Root layout: sidebar + main + statusbar
│   ├── app.css                 # Global styles, CSS vars, fonts
│   ├── lib/
│   │   ├── types.ts            # TS interfaces
│   │   ├── api.ts              # invoke() wrappers
│   │   ├── stores.ts           # Svelte stores + derived category tree
│   │   └── utils.ts            # wordCount, lineCount, formatDate
│   ├── components/
│   │   ├── Sidebar.svelte      # Collapsible container + mode toggle
│   │   ├── DocumentList.svelte # Scrollable doc list (recent mode)
│   │   ├── DocumentCard.svelte # Title, date, preview, tags
│   │   ├── CategoryTree.svelte # Tree view with nested docs (category mode)
│   │   ├── CategoryNode.svelte # Recursive tree node with doc children
│   │   ├── TagList.svelte      # Docs grouped by tag (tags mode)
│   │   ├── MetadataPanel.svelte# Top bar: title/tags/category editor
│   │   ├── Editor.svelte       # Textarea with auto-save + flush on switch/close
│   │   ├── StatusBar.svelte    # Word/line count, spellcheck toggle
│   │   └── TagInput.svelte     # Chip-style tag management
│   └── assets/fonts/
│       ├── JetBrainsMono-Regular.woff2
│       └── JetBrainsMono-Bold.woff2
└── src-tauri/
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities/default.json
    └── src/
        ├── main.rs             # Entry point, calls lib::run()
        ├── lib.rs              # Tauri builder, menu, state setup, import handler
        ├── config.rs           # AppConfig: read/write config.json, DB path resolution
        ├── db.rs               # DB init, migrations, relocate(), AppDatabase struct
        ├── models.rs           # Rust structs (Document, Category, etc.)
        ├── errors.rs           # AppError with From impls
        ├── commands/
        │   ├── mod.rs
        │   ├── documents.rs    # list, get, create, update, delete
        │   └── categories.rs   # list, create, delete, ensure_path
        └── bin/
            └── cli.rs          # `pw` CLI binary
```

## Tauri Commands
| Command | Input | Output |
|---------|-------|--------|
| `list_documents` | none | `Vec<DocumentSummary>` |
| `get_document` | `id: i64` | `Document` |
| `create_document` | `CreateDocumentInput` | `Document` |
| `update_document` | `id: i64, UpdateDocumentInput` | `Document` |
| `delete_document` | `id: i64` | `()` |
| `list_categories` | none | `Vec<Category>` |
| `create_category` | `name, parent_id?` | `Category` |
| `delete_category` | `id: i64` | `()` |
| `ensure_category_path` | `path: String` | `i64` (leaf ID) |

## CLI (`pw`)
```
pw categories                       # show category tree (alias: pw cats)
pw tags                             # list all tags with document counts
pw find [query]                     # search by title, or list all
pw find --tag draft                 # find docs by tag
pw read <id>                        # print document to stdout
pw edit <id> --title "New Title"    # rename
pw edit <id> --add-tag / --remove-tag
pw edit <id> --category poems/2026  # set category
pw edit <id> --clear-category       # remove category
pw import *.md                      # import .txt/.md files
pw import --category journal --tag new notes/*.txt
```
Global option: `--db-dir <path>` overrides database location.

Build: `cargo build --bin pw --release` (from `src-tauri/`).

## Key Design Decisions
- **Plain `<textarea>`** for editor — native spellcheck, zero deps, typewriter feel
- **rusqlite on Rust side** (not tauri-plugin-sql) — type safety, no SQL from frontend
- **Flat categories from backend, tree built on frontend** — reactive derived store
- **`ensure_category_path`** — accepts "poems/2026/March", creates missing nodes
- **800ms debounced auto-save** + flush on document switch + flush on window close
- **Single category per document** — nullable FK on documents table
- **Three sidebar modes** — Recent / Category / Tags, toggled via tab buttons
- **Clicking a doc opens it immediately** — no intermediate metadata screen; metadata is in the top bar
- **Status bar below editor only** — not full-width, only visible when editing
- **File import** — via native menu (⌘I) or CLI; title from `# heading` or filename; file creation date preserved
- **Configurable DB location** — via File menu; persisted in config.json

## Build & Run
```bash
npm install
npm run tauri dev    # development
npm run tauri build  # production
```
