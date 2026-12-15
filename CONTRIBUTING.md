# Contributing to Slint Designer

Thank you for checking out Slint Designer and helping make it better.

## Table of Contents

- [Ways to Contribute](#ways-to-contribute)
- [Prerequisites](#prerequisites)
- [Project Layout](#project-layout)
- [Development Workflow](#development-workflow)
- [Pull Request Guidelines](#pull-request-guidelines)
- [Licensing of Contributions](#licensing-of-contributions)

## Ways to Contribute

- **Bug Reports**: Open an issue describing what happened, what you expected, the `.slint` snippet involved (if applicable), and any errors shown in the **Diagnostics** panel.
- **Feature & UX Suggestions**: Propose workflow improvements for the canvas, Property Editor, Object Inspector, or Slots & States mode.
- **Code & UI Pull Requests**: Fix bugs or implement improvements in Rust (`src/`) or Slint (`ui/`).

## Prerequisites

- **Rust Toolchain**: Rust `2024` edition (`cargo` and `rustc` via [rustup](https://rustup.rs/)).
- **Platform Build Dependencies**: Standard native windowing/graphics libraries required by Slint on Windows, macOS, or Linux.

## Project Layout

```text
src/
  main.rs                 Application entry point, UI callbacks, and preview runner
  ast/                    .slint AST model, parser, and round-trip source serializer
  catalog/                Widget definitions, property schemas, and palette generator
  commands/               Undo/redo command stack for source edits
  project/                Start screen launcher, templates, settings, and resource scanner
  runtime/                AppController state, canvas hit-testing, docking, and offscreen renderer
ui/
  main_window.slint       Main IDE shell, menu bar, toolbar, and dock layout
  canvas/                 Interactive WYSIWYG form editor canvas
  components/             Reusable dock panels, floating panels, icon buttons, and panel slots
  dialogs/                Start screen, Palette Editor, MenuBar Builder, Resource Chooser
  panels/                 Widget Box, Resource Browser, Object Inspector, Property Editor, Code Editor, Slots & States, Diagnostics
  theme/                  Studio theme color, spacing, and typography tokens
```

## Development Workflow

1. Fork the repository and create a feature branch:
   ```bash
   git checkout -b fix/my-change
   ```
2. Run the test suite to confirm everything builds and passes before making changes:
   ```bash
   cargo test
   ```
3. Make focused edits in `src/` or `ui/`. Avoid duplicating logic across modules—reuse existing helpers in `src/ast/serializer.rs`, `src/runtime/canvas_logic.rs`, and `ui/theme/tokens.slint`.
4. Verify both compilation (including `.slint` UI compilation via `build.rs`) and tests after your final edit:
   ```bash
   cargo test
   cargo run
   ```

## Pull Request Guidelines

- Keep pull requests focused on a single bug fix or feature.
- Explain **what** changed and **why** in the PR description.
- Ensure `cargo test` passes with zero errors.
- Follow the [Code of Conduct](CODE_OF_CONDUCT.md) in all discussions and reviews.

## Licensing of Contributions

Please read [LICENSE](LICENSE) before contributing. By submitting a pull request or patch, you grant the copyright holder the rights described in Section 4 of [LICENSE](LICENSE).
