<div align="center">

<img src="https://github.com/morsuk/rustboard/blob/master/.github/rustboard_logo.png" alt="Rustboard Logo" width="145" height="145" />

# Rustboard

An interactive digital whiteboard built with **Rust** and **Leptos**, designed for brainstorming, math, geometry, and real-time peer-to-peer collaboration.

[![Live Demo](https://img.shields.io/badge/Live%20Demo-Play%20in%20Browser-2563eb?style=for-the-badge)](https://morsuk.github.io/rustboard/)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Leptos](https://img.shields.io/badge/Leptos-EF3939?style=for-the-badge&logo=leptos&logoColor=white)
![WebRTC](https://img.shields.io/badge/WebRTC-P2P-333333?style=for-the-badge&logo=webrtc&logoColor=white)

</div>

---

## Key Features

### Drawing, Annotation & Canvas
- **Handwriting & Marker**: Smooth freehand ink with customizable colors, stroke widths, and opacity
- **Highlighter**: Semi-transparent highlighting for calling out key notes and drawings
- **Sticky Notes**: Add quick, colorful callout notes directly onto the board
- **Lines & Arrows**: Draw straight lines and directional arrows with solid, dashed, and dotted styles
- **Measure Tool**: Measure distances directly on the canvas with clear numeric readouts and styled dimension lines
- **Math & Function Graphing**: Plot equations (such as `y = sin(x)` and `y = x^2/4 - 1`) on an interactive coordinate grid
- **Full Image Support**: Embed and display images directly on the whiteboard alongside your sketches and notes
- **Grid & Snapping**: Toggle background grid visibility and snap objects to the grid for clean alignment
- **History, Macros & Viewport Controls**: Full undo/redo support, a history inspector panel, macros support, zoom controls, coordinate readout, and a fit/reset view button

![Whiteboard](https://github.com/morsuk/rustboard/blob/master/.github/whiteboard_blank.png)

## Showcase

![Tools & Features Showcase](https://github.com/morsuk/rustboard/blob/master/.github/feature_showcase.png)

### 2D Polygon Generator
Create customizable 2D polygons with fine-grained geometric controls:
- Adjustable number of sides, regular polygon toggle, and right-angle option at vertex `A`
- Optional **Inscribed**, **Circumscribed**, or **Both** circles with custom color and line style (Solid, Dashed, Dotted)
- Custom stroke width, fill toggle, vertex labels (automatic letters or custom labels), and per-side color and line style configuration (including copying the first side's style to all sides)

![Polygon Generator](https://github.com/morsuk/rustboard/blob/master/.github/polygon_generator.png)

### 3D Shape Generator
Generate projected 3D geometric solids with live preview and view controls:
- Supports **Cube**, **Cuboid**, **Prism**, **Pyramid**, **Cylinder**, **Cone**, **Sphere**, **Tetrahedron**, and **Octahedron**
- Adjust base sides and height, plus **Rotate** and **Tilt** angles
- Configure **hidden edges** (toggle visibility, opacity, and Solid/Dashed/Dotted style), height line display, line color/width, face fill, and automatic or custom vertex labels

![3D Shape Generator](https://github.com/morsuk/rustboard/blob/master/.github/3d_shape_generator.png)

### Real-Time P2P Collaboration
- **Live Multiplayer Sessions**: Start a session or join an existing one with a code or link
- **Live Cursors & Names**: See collaborators' cursors, names, and board updates in real time
- **Peer-to-Peer Architecture**: Board data travels directly between browsers via **WebRTC** (peer-to-peer), using a PeerJS broker for signaling and an encrypted relay fallback when direct connections aren't possible

![Collaborate Modal](https://github.com/morsuk/rustboard/blob/master/.github/collaboration_modal.png)

### Localization & Custom Language Packs
- Built-in support for **English (`EN`)** and **Polski (`PL`)**
- **Import / Export Language Packs**: Download a JSON template (keyed by English strings), translate the values, and import custom language packs directly in the app

![Language Settings](https://github.com/morsuk/rustboard/blob/master/.github/language_modal.png)

---

## Running & Deployment

### Play Online (GitHub Pages)
The project uses a GitHub Actions workflow to build the Leptos app and publish it automatically so you can open and run the board straight from a link:
- **Live URL:** [https://morsuk.github.io/rustboard/](https://morsuk.github.io/rustboard/)
- **Workflow:** `.github/workflows/` (builds with Rust + WebAssembly and deploys to GitHub Pages)

### Run Locally
#### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (latest stable toolchain recommended)
- `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- `trunk` (recommended for building and serving Leptos web apps: `cargo install trunk`)

#### Clone & Serve
```bash
git clone [https://github.com/morsuk/rustboard.git](https://github.com/morsuk/rustboard.git)
cd rustboard
trunk serve --open
