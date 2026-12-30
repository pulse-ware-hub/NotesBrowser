# Emmanuel ROMAIN - 2026
# Pulse-ware

# Notes Browser

🇫🇷 [Lire en français](LISEZ-MOI.md)

A Markdown notes and course manager for macOS in the spirit of Apple Notes: a folder tree, a list and an editor.
A lightweight native app (Tauri 2: Rust core + React interface) that stores your data **locally** in SQLite.

<p align="center"><img src="docs/screenshot.png" alt="Notes Browser main window" width="820"></p>

## Features

- Nested **folders**: “My notes” (the default folder, which cannot be deleted), plus **Cours** (courses) and
  **Projets** (projects), created on first launch. Rename, delete or add folders and sub-folders.
- **Markdown** with a formatting toolbar and an **Edit / Preview** switch (`⇧⌘P`). **Copy** takes the whole note;
  each code block in the preview has its own Copy button.
- **Images**: paste a screenshot (`⌘V`), drop a file or use the image button (PNG, JPEG, GIF, WebP, SVG, 20 MB max).
  They live in a single store without duplicates: moving a note never breaks a link.
- **Diagrams**: ```` ```mermaid ```` blocks are drawn in the preview.
- **Code blocks**: Bash, Python, JavaScript, YAML, JSON, SQL or Mermaid (`⌥⌘1…7`).
- **Sorting** is alphabetical by default (case and accents ignored, 2 before 10). The ⇅ button offers Z → A, date
  modified (list) or **manual** drag-and-drop order. The choice is remembered.
- Resizable **columns** (drag their edge, double-click for the default width), which can also be collapsed.
- **Tags** with autocompletion, favorites, pinned notes, trash (30 days), version history.
- Instant **search** (title, content, tags; accents ignored). Clicking a result goes to the first occurrence.
- **AI formatting** (Claude or Gemini): headings, lists, tables, code blocks, without changing the content.
- **Import and export**: Markdown folder with its subfolders and images, CSV, full `.zip` backup.
- **French** and **English** interface, automatic light or dark theme.

## Requirements

| Tool | Tested version | Installation |
|---|---|---|
| macOS | 26 (Apple Silicon) | — |
| Xcode Command Line Tools | — | `xcode-select --install` (full Xcode is **not** required) |
| Node.js + npm | 24 / 11 | <https://nodejs.org> |
| Rust (via rustup) | 1.97 | <https://rustup.rs> |

## Getting started

```bash
cd NotesBrowser
npm install
npm run tauri dev
```

The first Rust build takes a few minutes; later ones are fast. The frontend hot-reloads and the Rust core
recompiles automatically on every change.

| Command | Purpose |
|---|---|
| `npm run tauri dev` | Native app (real SQLite, Keychain) |
| `npm run dev` | Interface only, in a browser, with an **in-memory mock backend** (`src/dev-mock.ts`) — handy for testing the UI, no persistence |
| `npm run build` | TypeScript check + frontend build |
| `cd src-tauri && cargo test --lib` | Rust core tests |
| `npm run tauri build -- --bundles app` | Builds `Notes Browser.app` (~7 MB) in `src-tauri/target/release/bundle/macos/` |

The built application is located at `src-tauri/target/release/bundle/macos/Notes Browser.app`.

It is **not signed**: on first launch, right-click ▸ **Open** (Gatekeeper).

## Usage

### Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `⌘N` / `⇧⌘N` | New note / new folder |
| `⌘F` | Search |
| `⌥⌘S` / `⌥⌘L` | Collapse the sidebar / the note list |
| `⌘B` / `⌘I` / `⇧⌘X` | Bold / italic / strikethrough |
| `⇧⌘H` | Heading |
| `⌘E` / `⌥⌘C` | Inline code / code block |
| `⇧⌘8` / `⇧⌘7` / `⇧⌘L` | Bulleted / numbered / task list |
| `⇧⌘9` / `⌘K` | Quote / link |
| `⌥↑` / `⌥↓` | Move the line |
| `⇧⌘D` / `⌘/` | Duplicate / comment the line |

The ⌨ button in the toolbar lists them. Closing the window (or `⌘Q`) quits the application.

### Import, export and backup

Everything is in the **Backup** menu, at the bottom of the sidebar.

- **Import a Markdown folder**: keeps the subfolders and copies local images located inside the chosen folder.
  Obsidian's `![[image.png]]` syntax is not supported.
- **Export everything as Markdown**: images are copied into `_images` subfolders.
- **Full backup**: a `.zip` with the library and the images. `.json` backups can also be imported.

Image links in a note copied with **Copy** only work inside Notes Browser.

### AI formatting

1. Open **Settings** (gear icon at the bottom of the sidebar).
2. Choose **Claude** or **Gemini**, paste your API key, then **Test connection**.
3. In the editor, click **Format**.

Keys are stored in the **macOS Keychain**. The note text is sent to the provider you choose; the images themselves are
not. Keys: <https://console.anthropic.com> · <https://aistudio.google.com/apikey>.

### Data

In `~/Library/Application Support/com.pulseware.notesbrowser/`: the `notesbrowser.db` database and the
`attachments/` folder (images). An image used by no note or version is deleted at startup, after 24 h.

## Project structure

```
NotesBrowser/
├── src/                  React + TypeScript interface
│   ├── assets/           App icon and Pulse-Ware logo
│   ├── components/       Sidebar, PromptList, Editor, AiPanel…
│   ├── i18n/             fr.ts / en.ts dictionaries
│   ├── images.ts         Attached images
│   ├── mermaid.ts        Diagrams
│   ├── dev-mock.ts       Mock backend (browser only)
│   └── styles.css
├── src-tauri/            Rust core
│   ├── icons/            Application icons
│   └── src/
│       ├── store.rs        SQLite: schema, search, versions, exports
│       ├── attachments.rs  Image store, .zip backup
│       ├── md_import.rs    Markdown folder import
│       ├── commands.rs     Tauri commands
│       └── ai.rs           Claude / Gemini, Keychain
├── docs/                 README screenshots
├── LICENSE               GNU AGPL-3.0
└── README.md / LISEZ-MOI.md
```

## Troubleshooting

| Symptom | What to try |
|---|---|
| `Port 1420 is already in use` | Another `tauri dev` / `vite` is running: `pkill -f vite`, or close the old one |
| “API key rejected” error | The key is invalid or lacks permissions; save it again in Settings |
| `cargo`: error about `serde` | After editing `Cargo.toml`, run `cargo build` (not just `cargo test`) |
| `cargo`: `linking with cc failed` / `tapi error: malformed file … unknown architecture` | The default macOS SDK is newer than the linker: update the Command Line Tools (`softwareupdate --list`), or build against an older SDK, e.g. `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk npm run tauri dev` |
| `cargo`: `failed to read plugin permissions … No such file or directory` | The project folder was moved and `target/` still points to the old path: `cd src-tauri && cargo clean` |

## Uninstalling

Delete `Notes Browser.app`, then make sure this folder is empty or removed:
`~/Library/Application Support/com.pulseware.notesbrowser/`

## License

<p><img src="src/assets/pulseware-logo.png" width="64" alt="Pulse-Ware"></p>

Emmanuel ROMAIN - 2026  
Pulse-Ware

GNU AGPL-3.0 — see [`LICENSE`](LICENSE).
