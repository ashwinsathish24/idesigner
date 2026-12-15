# Third-Party Notices

Slint Designer is built using the third-party Rust crates listed in `Cargo.toml`. Each crate remains the property of its respective copyright holders and is governed by its own license terms.

## Direct Dependencies (`Cargo.toml`)

| Crate | Version | License | Purpose in Slint Designer |
| --- | --- | --- | --- |
| `slint` | `1.9` | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | Native UI framework for the designer shell |
| `slint-build` | `1.9` | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | Build-time compilation of `ui/*.slint` |
| `slint-interpreter` | `1.9` | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | Live runtime compilation and preview window execution |
| `i-slint-compiler` | `1.19` | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | Compiler diagnostics and source path metadata |
| `i-slint-core` | `1.19` | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | Offscreen rendering context and software pixel rendering |
| `tokio` | `1` | `MIT` | Async runtime used by the compiler/interpreter worker |
| `flume` | `0.11` | `Apache-2.0 OR MIT` | Multi-producer/consumer channels between UI and runtime worker |
| `serde` | `1` | `MIT OR Apache-2.0` | Serialization framework for project settings and palette data |
| `serde_json` | `1` | `MIT OR Apache-2.0` | JSON persistence for settings, palette JSON, and live preview handoff |
| `tracing` | `0.1` | `MIT` | Structured logging and diagnostics instrumentation |
| `tracing-subscriber` | `0.3` | `MIT` | Log formatting and environment filter subscriber |

## Notes

- **Slint Licensing**: Slint is dual/triple-licensed by SixtyFPS GmbH. Any use of Slint itself must comply with the GPLv3, Slint Royalty-Free, or Slint Commercial license terms.
- **MIT & Apache-2.0 Crates**: Crates licensed under MIT or Apache-2.0 retain their original copyright notices and disclaimers in their respective crate distributions via `crates.io`.
