# Migration from the current HardwareMon

The rewrite branch is derived from main at `d20906fe86f1aab93e39c8174a498d58095327d2`. Its tree intentionally omits production Python, Flutter, native app projects and release pipelines. They are preserved in [the original commit](https://github.com/louisboii747/HardwareMon/tree/d20906fe86f1aab93e39c8174a498d58095327d2) and on [main](https://github.com/louisboii747/HardwareMon/tree/main).

Use the [current documentation](https://github.com/louisboii747/HardwareMon/blob/d20906fe86f1aab93e39c8174a498d58095327d2/README.current.md) and [product specification](https://github.com/louisboii747/HardwareMon/blob/d20906fe86f1aab93e39c8174a498d58095327d2/PRODUCT.md) as the legacy feature inventory, not as new architecture requirements.

| Existing area | Planned replacement |
| --- | --- |
| Python/FastAPI desktop backend | Rust core and native collectors; direct calls |
| Flutter desktop | Rust GPU desktop UI on Windows/Linux; SwiftUI on macOS |
| Native Android and iOS work | Thin Kotlin/Compose and SwiftUI shells over shared Rust |
| Local SQLite history and preferences | Versioned storage and explicit migration |
| Benchmarks, process tools, alerts, gaming and plugins | Feature-by-feature parity, subject to platform support |
| Packaging and release automation | New validated platform packaging |

Before switching a user's installation, inventory schemas and settings, implement a tested non-destructive import, back up old data and provide a rollback path. Keep legacy releases available until a replacement is verified. Review privacy and security documentation for the new implementation before release.
