# Whiteboard

A whiteboard app written in Rust with [Leptos](https://leptos.dev) (0.8, CSR).

## Run

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --open
```

## Layout

```
src/
  main.rs                    entry point
  app/                       application shell
    mod.rs                   <App/> component, global effects, layout
    state.rs                 AppState (signals) + ApplicationContext
    commands.rs              every user-facing action (undo, zoom, export, ...)
    shortcuts.rs             keyboard shortcuts
    storage.rs               localStorage helpers (theme, ui scale)
  core/                      engine plumbing, no UI
    canvas.rs                CanvasSize, PointerInput, DrawingContext (3 layers)
    render_loop.rs           dirty flags + requestAnimationFrame loop
    workspace.rs             camera, objects, selection, undo/redo
    color.rs
  math/                      Vector2, Matrix2x2, BoundingBox, BoundingCircle
  misc/                      Theme, icon paths
  whiteboard/                board logic
    board.rs                 pointer/wheel dispatch + layer rendering
    objects/                 things that live on the board (Stroke, ShapeObject)
    tools/                   one file per tool + the registry (tools/mod.rs)
  ui_components/             Leptos UI
    config/                  <- add toolbar items, menus and inspector panels here
    toolbar.rs topbar.rs inspector.rs board_canvas.rs status_bar.rs dialog.rs
    fields.rs icon.rs        reusable widgets
```

## Extending

* **New tool**: add `whiteboard/tools/my_tool.rs` implementing `Tool`, add it to
  `tools::all()`, and add `tool("my_tool")` to `ui_components/config/toolbar.rs`.
* **New menu entry**: add a `MenuAction` in `ui_components/config/menus.rs`.
* **New inspector panel**: write a `fn() -> AnyView` and add a `PanelDefinition`
  in `ui_components/config/panels.rs` (`.for_tools(&[...])` limits it to some tools).
* **New board object**: implement `WorkspaceObject` (see `whiteboard/objects/stroke.rs`).

## Features

* Tools: select, pan, marker, eraser, line, arrow, rectangle, ellipse, diamond.
* Smooth animated zoom (Ctrl+wheel / pinch, buttons, Fit with `F`).
* Select tool: click, Shift/Ctrl+click to add, drag a box to select several, drag to move,
  8 handles to resize, arrow keys to nudge.
* Objects stay editable: with a selection the inspector changes colour, width, opacity,
  stroke style (solid / dashed / dotted), fill and corner radius.
* Shapes have their own stroke settings, separate from the marker.
* Copy / cut / paste / duplicate, bring to front / send to back, undo / redo.
* Hatch and cross-hatch fills (with adjustable gap) for every fillable shape.
* Polygon generator (toolbar button / Insert menu): 3-24 sides, regular or irregular, optional
  right angle, inscribed / circumscribed circles, per-side color and dash style, automatic or custom
  vertex labels, live preview. Select a polygon and press "Edit polygon..." to reopen it.
* Rotate anything: drag the knob above the selection (Shift snaps to 15 degrees), use the
  Rotate buttons, `,` `.` (15 degrees) or `<` `>` (90 degrees). Works on strokes, shapes, polygons,
  3D shapes and graphs, and on groups.
* 3D shape generator: cube, cuboid, prism, pyramid, cylinder, cone, sphere, tetrahedron, octahedron.
  Rotate / tilt the view, hidden edges are drawn dashed and translucent (style and opacity are
  adjustable), optional height line, labelled vertices, filled or hatched faces.
* Graph object (graphing calculator): up to 4 functions y = f(x) with a small expression parser,
  adjustable ranges, auto y range, grid / axes / numbers, and marks for roots and intersections.
* Undo / redo history: 500 steps, every step has a name, and the History panel lets you jump
  anywhere on the timeline.
* Real-time collaboration: "Share" starts a session and gives you an invite link
  (`...#join=<id>`). Guests see every change, live cursors and names. Peer-to-peer over WebRTC
  with PeerJS's free broker for the introduction and the free Open Relay TURN service as fallback.
  Undo only undoes your own actions.
* More tools: lasso select, highlighter, text and sticky notes (double-click or "Edit text…" to change
  them), eyedropper, fill bucket and a measuring tool that writes the length next to the line.
* Images: paste from the clipboard (Ctrl+V), drop image files onto the page, or Insert > Image.
  Images are stored inside the board file, can be moved, resized, rotated and faded, and are shrunk
  to 2400 px on import if they are larger.
* Performance: a quadtree finds the objects near the view / pointer, strokes are cached as browser
  paths, tiny objects are skipped, and big boards autosave less eagerly and keep a bounded undo history.
* Macros: select objects and press `Ctrl+Shift+1..9/0` (or Save in the Macros panel) to store them;
  press `1..9/0` to paste a copy at the pointer. Macros are remembered in the browser.
* Languages: English and Polish are built in; any JSON language pack can be imported (top bar -> language).
* Autosave in the browser, Save / Open `.wb` files, export PNG.

## Adding editable properties

Add the field to `core/style.rs::ObjectStyle`, handle it in the object's `with_style`,
and add a control in `ui_components/config/panels.rs`.

## Collaboration notes

* `src/collab/collab.js` wraps PeerJS (loaded from a CDN in `index.html`). The host's peer id is the room id.
* Objects have stable ids; each frame in which the board changed it is diffed against the last synced
  state and only `set` / `del` / `order` messages are sent (`src/collab/mod.rs`).
* To use your own servers instead of the free ones, change the `ICE` list (STUN / TURN) in `collab.js`
  and pass a PeerJS `host` option to `new window.Peer(...)`.

## Language packs

`lang/en.json` and `lang/pl.json` are compiled in. A pack looks like:

```json
{
  "meta": { "code": "de", "name": "Deutsch", "plural": "en" },
  "strings": { "Undo": "Rückgängig", "{n} objects selected#one": "{n} Objekt ausgewählt" }
}
```

Keys are the English texts, so anything you do not translate simply stays English. `{n}`-style
placeholders are kept, and plural forms use the suffixes `#one`, `#few`, `#many`, `#other`
(`"plural": "pl"` selects the Polish rules). Users can import packs at run time from the language
dialog (they are stored in the browser), and "Download template" gives them `en.json` to start from.
To ship a new built-in language, add the file to `lang/` and list it in `src/i18n/mod.rs`.

New UI text: write it in English and wrap it in `t("...")` (or `tf`/`t_plural`), then add the key to
`lang/en.json` and the translations.

## Desktop app (Windows `.exe`, Linux packages)

The web app is wrapped with [Tauri](https://tauri.app), so the desktop version is the same code with
native installers (small: it uses the system webview). Everything is in `src-tauri/`.

| You are on | Run | You get (in `src-tauri/target/release/bundle/`) |
|---|---|---|
| Windows | `.\scripts\build-desktop.ps1` | `nsis/Whiteboard_…_x64-setup.exe`, `msi/….msi`, plus the portable `src-tauri\target\release\whiteboard-desktop.exe` |
| Linux | `./scripts/setup-linux-deps.sh` once, then `./scripts/build-desktop.sh` | `deb/….deb`, `rpm/….rpm`, `appimage/….AppImage` |

The scripts install `trunk` and the Tauri CLI for you (you only need Rust from <https://rustup.rs>;
on Windows also the "Desktop development with C++" build tools).

**No Windows machine?** A Windows `.exe` is best built on Windows. The workflow
`.github/workflows/desktop.yml` does it for you: push the project to GitHub, open the *Actions* tab and run
"Desktop builds" (or push a tag such as `v0.1.0` to get a release with all installers attached).

Develop with the desktop window: `cargo tauri dev` (starts `trunk serve` and opens the app).

Notes:

* Saving files uses the native "Save as" dialog on desktop (`src/desktop.js`, `save_file` in
  `src-tauri/src/main.rs`); in a browser it downloads as before.
* The invite *link* of a collaboration session only works for a web-hosted copy of the app. From the
  desktop app share the **room code** instead: others paste it under Share (in the app or on the web).
* Change the app name, identifier and version in `src-tauri/tauri.conf.json`. To use your own icon
  run `cargo tauri icon path/to/icon.png`.

## Save format

`.wb` files are binary (version 2). Layout:

```
"WBRD"            4 bytes   magic
version           u16       2
flags             u16       reserved
object count      u32
object records…   tag u8, length u32, data   (the length lets old readers skip unknown objects)
```

Numbers are raw little-endian bytes (`f32` = 4 bytes, `u32` = 4 bytes), colours are 4 bytes (RGBA),
flags and enums are one byte, and text and blobs are a `u32` length followed by the bytes. Images are
stored as their encoded bytes (PNG / JPEG / WebP) inside their record, so a board file is complete on
its own. Files from older versions (text, `whiteboard-v1`) can still be opened.

The record layout of every object type is next to the type: `write_binary` / `read_binary` in
`src/whiteboard/objects/*.rs`; the helpers are in `src/core/binary.rs`. To add a field, write it at
the end of the record and read it back in the same order (and bump `FORMAT_VERSION` if old readers
would misread the file).

The browser autosave uses the same bytes, kept in IndexedDB (no 5 MB limit, so boards with images
fit). Collaboration sends the same records, base64-encoded, over the text protocol.

## Icons

Every icon is a plain SVG file in `assets/icons/` (24x24 viewBox, stroked with `currentColor`, so
it follows the theme). They are embedded at build time by `src/misc/icons.rs`. Edit a file to restyle
an icon; to add one, drop a `.svg` there and add one `include_str!` line to `icons.rs`.

## Where things are kept

* Autosaved board and macros: the desktop app writes files into its data folder (`kv_put` / `kv_get`
  in `src-tauri/src/main.rs`, e.g. `%APPDATA%\com.example.whiteboard\macros.bin` on Windows); the
  browser uses IndexedDB (localStorage as a last resort). See `src/store.js`.
* Settings (theme, language, UI size, your name): localStorage.
