# PrettyWriter

## What We're Building

PrettyWriter is a desktop writing application for macOS — a simple, elegant word processor in the spirit of iA Writer. The goal is a distraction-free writing environment with a dark typewriter aesthetic: black background, soft white monospaced text, and nothing else competing for the writer's attention.

Unlike iA Writer or other writing tools that store documents as individual text/markdown files on disk, PrettyWriter keeps all documents in a local SQLite database. Each document has a title, body, creation and update timestamps, freeform tags, and can be filed into one or more categories.

### The Category System

Categories are hierarchical — they form a tree structure like folders. A category can contain subcategories to any depth (e.g. `poems/2026/March/`). The key difference from a traditional folder system is that a single document can belong to multiple category paths simultaneously. For example, one poem could live in `poems/2026/March/`, `poems/love/`, and `letters/` all at once. This gives the writer flexible, overlapping ways to organise their work without duplicating documents.

### The Interface

The app has three main areas:

1. **Sidebar (left, hideable):** Shows a scrollable list of all documents. Each entry displays the document's title, date, tags, and the first line or two of the body text as a preview. Clicking a document in the list selects it and shows its metadata (title, dates, tags, category assignments) in an editable panel in the main area. The sidebar also contains a collapsible category tree for browsing and managing the folder structure. The sidebar can be toggled open/closed to give the writer a full-width distraction-free view.

2. **Main content area (centre):** When a document is selected but not yet opened, this shows the metadata panel where the writer can edit the document's title, tags, and category assignments, and see its creation/update dates. Clicking "Open" switches to the full editor view — a clean, full-width textarea styled like a typewriter: monospaced font (JetBrains Mono), generous line height and padding, a soft green caret. The editor auto-saves after 800ms of inactivity.

3. **Status bar (bottom):** A slim bar showing word count, line count, and a toggle to turn browser spellcheck on or off. Only visible when a document is open in the editor.

### The Aesthetic

Dark, minimal, monospace. No gradients, no shadows, no rounded corners except on small interactive elements. The look is "text editor in a dark terminal" — not "modern SaaS app." Background is `#1a1a1a`, text is `#d4d4d4` (11.4:1 contrast ratio, exceeding WCAG AAA), with a muted teal accent (`#55aa99`) for the caret and active state indicators.

## Tech Stack
- **Backend:** Tauri v2, Rust, rusqlite (bundled SQLite)
- **Frontend:** Svelte 5 + TypeScript, Vite
- **Font:** JetBrains Mono (bundled .woff2)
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
CREATE TABLE documents (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL DEFAULT 'Untitled',
    body TEXT NOT NULL DEFAULT '',
    tags TEXT NOT NULL DEFAULT '[]',  -- JSON array of strings
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    parent_id INTEGER REFERENCES categories(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE document_categories (
    document_id INTEGER NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    PRIMARY KEY (document_id, category_id)
);
```
- Adjacency list model for hierarchical categories
- Documents assigned to leaf categories; full path derived via parent chain
- WAL mode + foreign keys enabled
- A document can belong to multiple category paths (e.g. poems/2026/March AND letters/)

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
│   ├── App.svelte              # Root grid layout
│   ├── app.css                 # Global styles, CSS vars, fonts
│   ├── lib/
│   │   ├── types.ts            # TS interfaces
│   │   ├── api.ts              # invoke() wrappers
│   │   ├── stores.ts           # Svelte stores + derived category tree
│   │   └── utils.ts            # wordCount, lineCount, formatDate
│   ├── components/
│   │   ├── Sidebar.svelte      # Collapsible container
│   │   ├── DocumentList.svelte # Scrollable doc list
│   │   ├── DocumentCard.svelte # Title, date, preview, tags
│   │   ├── CategoryTree.svelte # Tree root + add button
│   │   ├── CategoryNode.svelte # Recursive tree node
│   │   ├── MetadataPanel.svelte# Title/tags/categories editor
│   │   ├── Editor.svelte       # Textarea with auto-save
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
        ├── lib.rs              # Tauri builder, state setup, command registration
        ├── db.rs               # DB init, migrations, AppDatabase struct
        ├── models.rs           # Rust structs (Document, Category, etc.)
        ├── errors.rs           # AppError with From impls
        └── commands/
            ├── mod.rs
            ├── documents.rs    # list, get, create, update, delete
            └── categories.rs   # list, create, delete, ensure_path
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

## Key Design Decisions
- **Plain `<textarea>`** for editor — native spellcheck, zero deps, typewriter feel
- **rusqlite on Rust side** (not tauri-plugin-sql) — type safety, no SQL from frontend
- **Flat categories from backend, tree built on frontend** — reactive derived store
- **`ensure_category_path`** — accepts "poems/2026/March", creates missing nodes
- **800ms debounced auto-save** + save on window close event
- **Category assignment to leaf nodes** — full path derived via parent chain recursive CTE

## Build & Run
```bash
npm install
npm run tauri dev    # development
npm run tauri build  # production
```
