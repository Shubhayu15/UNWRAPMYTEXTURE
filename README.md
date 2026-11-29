<div align="center">
  <h1>UNWRAPMYTEXTURE v1.05</h1>
  <img src="assets/icon.ico" width="96" alt="UNWRAPMYTEXTURE icon">

  **A texture extraction and editing tool for 3D artists and game developers.**

  Turn ordinary photographs into clean, perspective-corrected textures ready for your 3D models and game environments.

  Select surfaces, correct their perspective, extract textures, arrange them on a canvas, make adjustments, and export your finished texture sheets.

  Built with Rust and egui.

</div>

---

## Features

### Selection Tools
- Four-point perspective selection for extracting angled surfaces as flat rectangles.
- Rectangle, ellipse, circle, polygon, and freehand lasso selection tools.
- Editable selections with movable points, resize handles, and drag-to-reposition support.
- Named and colour-coded selections for easier identification.
- Optional selection outlines, translucent fills, and perspective grid overlays.
- Multiple source images with independent selections.

### Texture Extraction
- Perspective correction with configurable output dimensions.
- Aspect-ratio locking and live extraction preview.
- Transparent backgrounds outside ellipse, polygon, and lasso selections.
- Automatic extraction and canvas insertion using Enter.
- Automatic texture re-extraction when linked selections are modified.
- Original source photographs remain unmodified.

### Canvas Workspace
- Custom canvas dimensions and square presets.
- Transparent or solid canvas backgrounds.
- Independent texture layers with move, stretch, rotate, flip, duplicate, delete, reorder, hide, and lock operations.
- Transform bounding boxes with corner, edge, and rotation handles.
- Numeric position, dimensions, and rotation controls.
- Snapping to canvas edges, centre lines, and other textures.
- Visual alignment guides.
- Canvas zoom, pan, Fit, and 100% viewing modes.
- One-click texture packing.

### Image Editing
- Non-destructive per-texture adjustments:
  - Brightness
  - Contrast
  - Invert
  - Black and White
  - Pixelation
- Circular texture eraser with adjustable brush radius.
- Non-destructive erasing with Undo and Redo support.
- Reset Transform and Reset Adjustments operations.
- Global Undo and Redo history.

### Export
- PNG, JPEG, and WebP export formats.
- Export the entire canvas.
- Export an individual selected texture.
- Batch export all textures.
- Optional output resizing.
- Power-of-two resolution presets from 256 × 256 to 4096 × 4096.

### Interface and Customisation
- Retro pixel-workstation interface.
- Custom application logo and pixel-art icons.
- Bundled bitmap-style pixel font.
- Three selectable colour themes:
  - Vintage Beige / Neon Purple
  - Retro Grey / Neon Orange
  - Classic Forest Green
- Drag-and-drop image importing.
- Startup welcome screen with configurable visibility.
- Integrated Help and keyboard shortcut reference.
- On-screen keyboard indicator and contextual tooltips.

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Enter` | Confirm selection |
| `Esc` | Cancel selection or transformation |
| `Ctrl + Z` | Undo |
| `Ctrl + Y` | Redo |
| `G` | Move selected texture |
| `R` | Rotate selected texture |
| `S` | Scale selected texture |
| `E` | Toggle eraser |
| `[` / `]` | Decrease / increase eraser radius |
| `X` / `Del` | Delete selected texture |
| `F1` | Open Help |

---

## Download

Pre-built releases for Windows, Linux, and macOS are available on the GitHub Releases page.

**[Download UNWRAPMYTEXTURE](https://github.com/Shubhayu15/UNWRAPMYTEXTURE/releases/tag/UNWRAPMYTEXTURE_v1.05)**

---

## Building from Source

Requires the stable [Rust toolchain](https://rustup.rs/).

Run the application:

```bash
cargo run --release
```

### Linux Dependencies

Ubuntu / Debian:

```bash
sudo apt install \
  libgtk-3-dev \
  libxkbcommon-dev \
  libwayland-dev \
  libxcb-render0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  libgl1-mesa-dev
```

Fedora:

```bash
sudo dnf install \
  gtk3-devel \
  libxkbcommon-devel \
  wayland-devel \
  libxcb-devel \
  mesa-libGL-devel
```

### Platform Build Scripts

**Windows (PowerShell):**

```powershell
.\scripts\build-windows.ps1
```

**Linux:**

```bash
bash scripts/build-linux.sh
```

**macOS:**

```bash
bash scripts/build-macos.sh
```

---

## Roadmap

- Project save and load functionality.
- Marker and brush-based selection.
- Stretch, Fit, Fill, and Crop extraction modes.

---

## License

This project is distributed under the [MIT License](LICENSE).
