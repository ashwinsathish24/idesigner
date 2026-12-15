<div align="center">

# Slint Designer

![Rust](https://img.shields.io/badge/Rust-2024-orange?style=flat-square&logo=rust)
![Slint](https://img.shields.io/badge/Slint-1.19-blue?style=flat-square)
![License](https://img.shields.io/badge/License-All%20Rights%20Reserved-red?style=flat-square)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey?style=flat-square)

**A Rust-native WYSIWYG visual UI designer for Slint.**

Build layouts, style palettes, wire interactive states, and preview live native windows while keeping your `.slint` source code clean and editable.

[Getting Started](#getting-started) · [Windows & Panels](#windows--panels) · [Widget Catalog](#widget-catalog) · [Menu Bar & Toolbar](#menu-bar--toolbar) · [Palette Editor](#palette-editor) · [Interactions & Modes](#interactions--object-modes) · [Architecture](#architecture)

<br />

![Slint Designer Preview](assets/preview.png)

</div>

Slint Designer is a visual drag-and-drop editor for building desktop and embedded UIs with Slint. Whether you want to drag widgets onto a screen without memorizing Slint syntax, or inspect and edit the generated `.slint` file side by side, everything stays synced with your `.slint` source file as the single source of truth.

---

## Table of Contents

- [Getting Started](#getting-started)
- [Windows & Panels](#windows--panels)
- [Widget Catalog](#widget-catalog)
  - [Layouts & Spacers](#1-layouts--spacers)
  - [Containers](#2-containers)
  - [Basic Primitives](#3-basic-primitives)
  - [Input & Controls](#4-input--controls)
  - [Item Views & Display](#5-item-views--display)
- [Menu Bar & Toolbar](#menu-bar--toolbar)
- [Palette Editor](#palette-editor)
- [Interactions & Object Modes](#interactions--object-modes)
- [Keyboard Shortcuts](#keyboard-shortcuts)
- [Architecture](#architecture)
- [Building from Source](#building-from-source)
- [Community, License & Third-Party Crates](#community-license--third-party-crates)

---

## Getting Started

1. Launch Slint Designer (`cargo run`).
2. On the **Start Screen**, choose to create a new project from a template (picking a project name and folder) or open an existing `.slint` file.
3. The main studio workspace opens with dockable panels around the central Form Editor canvas.
4. Drag widgets from the **Widget Box** onto the canvas, tweak their appearance in the **Property Editor**, wire clicks and hovers in **Slots & States Mode**, and press `Ctrl+R` anytime to test your app in a standalone window.

---

## Windows & Panels

Every panel in Slint Designer can be toggled from the **Windows** menu, docked into left/right/bottom areas, or floated.

| Window / Panel | What it does |
| --- | --- |
| **Start Screen** | The launch dialog for creating new `.slint` projects from templates or opening existing `.slint` files. |
| **Form Editor (Canvas)** | The central visual viewport showing a live offscreen-rendered preview of your UI. Supports click-to-select, drag-to-move, resize handles, snap-to-grid, zoom, panning, inline text editing on double-click, and interactive slot picking in Slots & States Mode. |
| **Widget Box** | Searchable palette of all Slint widgets grouped into 5 categories. Drag any widget onto the canvas (or double-click/activate to insert). |
| **Object Inspector** | Live hierarchical tree view of every component and element in your `.slint` file. Supports expanding/collapsing nodes, renaming element IDs, reordering children via drag-and-drop, and selecting overlapping or hidden widgets that are hard to click on the canvas. |
| **Property Editor** | Context-sensitive inspector for the selected widget. Shows properties grouped by category (`APPEARANCE`, `LAYOUT`, `TEXT`, `VALUE`, `SPACER`, etc.), plus **Object Modes** (`Default` + custom modes) and the **`+ Touch`** button. |
| **Resource Browser** | Scans your project folder for images, SVGs, and assets so you can browse, filter by prefix, and assign `@image-url(...)` assets to widgets. |
| **Code Editor** | Live source view of your `.slint` document. Edits made here re-parse and update the visual canvas, and visual edits stay formatted in the code. |
| **Slots & States** | Lists all wired signal-to-mode connections (for example, `button1.clicked -> panel1_mode = 1`) and lets you inspect or delete connections. |
| **Diagnostics** | Displays real-time Slint compiler `info`, `warning`, and `error` messages with exact line numbers (`L<line>:`) whenever your `.slint` source is recompiled. |
| **Palette Editor** | Modal tool for customizing your app's color palette across `Active`, `Inactive`, and `Disabled` states, with dark/light color-scheme support and one-click harmonious theme generation. |
| **MenuBar Builder** | Visual editor dialog for building and updating top-level `MenuBar` / `Menu` / `MenuItem` structures in your `.slint` file. |
| **Resource Chooser** | Picker dialog opened from image/icon property rows to select a local asset file and insert its `@image-url(...)` path. |
| **Live Preview Window** | Standalone native window launched via `Ctrl+R` (`--run-preview`) that runs your compiled `.slint` UI with your active style, dark/light mode, and palette applied. |

---

## Widget Catalog

### 1. Layouts & Spacers

| Widget | What it is & when to use it |
| --- | --- |
| **`VerticalBox`** | Stacks child widgets vertically from top to bottom with automatic spacing and padding. Use it for sidebars, forms, and stacked page sections. |
| **`HorizontalBox`** | Places child widgets side by side from left to right. Use it for top bars, button rows, split views, and multi-column layouts. |
| **`GridBox`** | Arranges widgets in a structured row-and-column grid. Use it for dashboards, forms with aligned labels/inputs, or keypad/tile grids. |
| **`Spacer`** | A flexible invisible stretch block (`horizontal-stretch: 1; vertical-stretch: 1;`) with always-visible subtle accent boundaries on the canvas. Drop it between widgets inside a `VerticalBox` or `HorizontalBox` to push items apart (for example, pushing a Settings button to the bottom of a sidebar). |

### 2. Containers

| Widget | What it is & when to use it |
| --- | --- |
| **`Window`** | Top-level application window container with `title`, `width`, `height`, `background`, and window flags. |
| **`Dialog`** | Modal-style dialog container with a `title` bar area for confirmation prompts or settings forms. |
| **`GroupBox`** | A bordered container with a section `title` header. Use it to visually group related form controls or settings. |
| **`ScrollView`** | Scrollable viewport container (`viewport-width`, `viewport-height`, `viewport-x`, `viewport-y`). Use it whenever content can grow taller or wider than the available panel space. |
| **`TabWidget`** | Multi-tab container where each `Tab` holds its own page content. Use it for tabbed settings screens or multi-view panels. |
| **`PopupWindow`** | Floating overlay popup container for dropdown menus, tooltips, or transient dialogs. |

### 3. Basic Primitives

| Widget | What it is & when to use it |
| --- | --- |
| **`Rectangle`** | Fundamental colored/bordered box (`background`, `border-radius`, `border-width`, `border-color`). Use it for cards, panels, dividers, badges, or background surfaces. |
| **`Text`** | Displays static or dynamic text (`text`, `color`, `font-size`, `font-weight`, `horizontal-alignment`, `vertical-alignment`). Double-click on the canvas to edit its text inline. |
| **`Image`** | Renders an image or SVG icon (`source: @image-url(...)`, `colorize`, `image-fit`). Use it for logos, thumbnails, and icons. |
| **`Path`** | Vector path primitive for custom SVG-style shapes and icons inside your UI. |
| **`TouchArea`** | Invisible interactive hit region that exposes pointer and hover events (`clicked`, `moved`, `pointer-event`, `has-hover`). Use it directly or add it onto any widget via the `+ Touch` button. |
| **`FocusScope`** | Captures keyboard focus and `key-pressed` events for shortcuts, navigation, and custom key handling. |

### 4. Input & Controls

| Widget | What it is & when to use it |
| --- | --- |
| **`Button`** | Standard clickable push button with `text`, `icon`, `colorize-icon`, and `clicked` callback. |
| **`CheckBox`** | Two-state checkbox (`checked`, `text`) for independent boolean options. |
| **`Switch`** | Modern toggle switch (`checked`, `text`) for on/off settings. |
| **`Slider`** | Draggable value slider (`minimum`, `maximum`, `value`) for numeric ranges like volume, opacity, or zoom. |
| **`SpinBox`** | Numeric stepper input (`value`) with increment/decrement controls. |
| **`LineEdit`** | Single-line text input (`text`, `placeholder-text`) for search bars, names, and form fields. |
| **`TextEdit`** | Multi-line text editor (`text`) for notes, descriptions, or longer input. |
| **`ComboBox`** | Dropdown selector (`model`, `current-value`) for choosing one item from a list of options. |
| **`DatePickerPopup`** | Built-in calendar date selection popup widget. |
| **`TimePickerPopup`** | Built-in clock time selection popup widget. |

### 5. Item Views & Display

| Widget | What it is & when to use it |
| --- | --- |
| **`StandardListView`** | Scrollable list of items driven by a `model` (for example, `[{ text: "Item 1" }, { text: "Item 2" }]`). |
| **`StandardTableView`** | Multi-column data table widget with configurable `columns` headers and rows. |
| **`ProgressIndicator`** | Determinate/indeterminate progress bar (`progress` from `0.0` to `1.0`) for showing task completion. |
| **`Spinner`** | Animated circular loading indicator (`indeterminate: true`) for background tasks. |
| **`AboutSlint`** | Standard Slint attribution/branding badge widget. |

---

## Menu Bar & Toolbar

### Menu Bar

- **File**
  - **Splash Screen...** (`Ctrl+N`): Opens the start screen info/project switcher prompt.
  - **Save** (`Ctrl+S`): Writes the current `.slint` document to disk.
  - **Run Live** (`Ctrl+R`): Compiles and launches the standalone Live Preview window.
- **Edit**
  - **Undo** (`Ctrl+Z`): Reverts the last AST/source edit on the undo stack.
  - **Redo** (`Ctrl+Y`): Reapplies the previously undone edit.
  - **Delete Selected** (`Delete`): Deletes the selected widget in Design Mode.
- **View**
  - **Bottom Dock**: Shows or hides the bottom panel dock (`Code Editor`, `Slots & States`, `Diagnostics`).
  - **Snap to Grid**: Toggles grid snapping when dragging or positioning widgets on the canvas.
  - **Grey background viewer**: Toggles a neutral grey canvas backdrop behind your artboard for checking light/transparent UI elements.
- **Windows**
  - Checkable toggles to show or hide **Widget Box**, **Resource Browser**, **Object Inspector**, **Property Editor**, **Code Editor**, **Slots & States**, and **Diagnostics**.
- **Tools**
  - **Palette Editor...**: Opens the live Palette Editor dialog.
- **Help**
  - **About slint-designer**: Displays application information.

### Top Toolbar

Quick-access icon buttons for **New**, **Open**, **Save**, **Undo**, **Redo**, the **Design Mode / Slots & States Mode** switcher, and the **Snap to Grid** magnet toggle.

---

## Palette Editor

Open **Tools -> Palette Editor...** to customize your app's theme colors visually without writing color code by hand:

- **7 Standard Palette Roles**: `Window`, `WindowText`, `Base`, `Text`, `Button`, `ButtonText`, and `Highlight`.
- **State Columns**: Customize each role across **Active**, **Inactive**, and **Disabled** states.
- **Harmonious Theme Generator**: Pick a single base/seed color and automatically generate balanced dark or light contrast roles across the entire palette.
- **Live Sync**: Changes apply immediately to both the designer's canvas preview and the standalone `Ctrl+R` Live Preview window, and persist with your project settings.

---

## Interactions & Object Modes

- **Hold `Ctrl` on Drop**: Dragging a widget from the Widget Box onto a layout snaps it into that container. Holding `Ctrl` when dropping ignores layouts and places the widget directly at the root level at your cursor position.
- **Auto-Formatted Property Inputs**: In the Property Editor, you do not need to manually type quotes around strings (`text`, `title`, `placeholder-text`) or `px` after numeric dimensions (`width`, `height`, `x`, `y`, `padding`, `spacing`, `font-size`). Slint Designer adds them automatically while still allowing bindings like `Palette.foreground` or `root.my_mode == 1 ? ...`.
- **Layout Background Color**: Every layout (`VerticalBox`, `HorizontalBox`, `GridBox`) has a `background` color property. Setting a color automatically wraps its contents in `Rectangle { background: <color>; <Layout> { ... } }` with `padding: 0px` on the outer layout; setting it back to `transparent` unwraps it cleanly.
- **Collapsible Layouts (`visible`)**: Setting `visible` to `false` on a layout recursively hides its contents and collapses `width`/`height` (or `max-width`/`max-height`) to `0px` so sibling elements expand into the freed space. Hidden elements cannot be accidentally selected on the canvas.
- **Object Modes**: Select any widget (including layouts without an ID) and click `+` in the Property Editor to create a new mode (such as `show`, `expanded`, or `active`). Select that mode in the dropdown and change any property to record its state overrides.
- **Adding a `TouchArea` (`+ Touch`)**: Select any widget and click `+ Touch` in the Property Editor. Container widgets receive a child `TouchArea`; leaf widgets like `Button` are wrapped in a `Rectangle` alongside a full-size `TouchArea`. In **Design Mode**, the widget stays in front so you can resize and position it; in **Slots & States Mode**, the `TouchArea` comes to the front so you can wire hover or pointer events.
- **Wiring Slots & States**: Switch to **Slots & States Mode** (the lock icon indicates layout editing is locked). `Ctrl+Click` a source widget on the canvas (or click it directly in the **Object Inspector**), pick a callback (such as `clicked`), then select the target widget and mode. Press `Esc` anytime to cancel an in-progress selection.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+R` | Launch standalone Live Preview window |
| `Ctrl+S` | Save current `.slint` file |
| `Ctrl+N` | Splash Screen prompt |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo |
| `Delete` | Delete selected widget (Design Mode) |
| `Esc` | Cancel active Slots & States selection or inline text edit |
| `Double-click` | Inline-edit text on text-based widgets in the canvas |

---

## Architecture

Slint Designer is built in Rust and keeps your `.slint` source file as the single source of truth:

- **AST & Serializer (`src/ast/`)**: Parses `.slint` files into a node tree with exact byte spans, applies property updates, layout wrapping, state-block mutations, and formatting without destroying existing code structure.
- **Offscreen Runtime (`src/runtime/`)**: Compiles the active `.slint` document in a background worker via `slint-interpreter`, renders frames offscreen, extracts live element bounding boxes (`component_positions`), manages panel docking, and streams compiler diagnostics to the UI.
- **Catalog & Palette (`src/catalog/`)**: Defines widget metadata, property schemas, and the HSL/luminance-based harmonious palette generator.
- **Project & Commands (`src/project/`, `src/commands/`)**: Handles project templates, persisted workspace settings, asset scanning, and undo/redo command history.

---

## Building from Source

Requires Rust (`2024` edition) and Cargo:

```bash
git clone https://github.com/ashwin-s/slint-designer.git
cd slint-designer
cargo test
cargo run
```

---

## Community, License & Third-Party Crates

- **Code of Conduct**: See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- **Contributing**: See [CONTRIBUTING.md](CONTRIBUTING.md)
- **Security Policy**: See [SECURITY.md](SECURITY.md)
- **License**: All rights reserved. No permission is granted to use, copy, modify, or distribute this software outside of viewing and collaborating on GitHub. See [LICENSE](LICENSE) for the full terms.
- **Third-Party Notices**: Open-source Rust crates used in this project are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
