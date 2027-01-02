# Third-Party Notices & Trademark Disclaimer

This repository's original Rust code, gallery shell, documentation, and tooling are licensed under the [MIT License](LICENSE) (`Copyright (c) 2026 Teasuk & Element Plus Rune Contributors`).

## Trademark & Non-Affiliation Notice

**Element Plus Rune** (`element-plus-rune`) is an **independent, unofficial** community implementation built in Rust on top of [Rune](https://github.com/anomalyco/rune).

- This project is **not affiliated with, sponsored by, maintained by, or endorsed by** Element Plus or its maintainers.
- "Element Plus" and related names or marks are the property of their respective owners and are used here strictly for descriptive and compatibility-reference purposes.
- No official Element Plus brand logos or proprietary commercial fonts are bundled in this repository.

---

## Summary of Third-Party Upstream Components & Assets

| Component | Version / Source | License | Where Used in This Repository |
| --- | --- | --- | --- |
| **Element Plus** | `2.14.10` ([`element-plus/element-plus`](https://github.com/element-plus/element-plus)) | MIT | Design language, SCSS token formulas, and locale tables (`crates/ep-tokens/src/locale/`) |
| **`@element-plus/icons-vue` / `@element-plus/icons-svg`** | `2.3.2` ([`element-plus/element-plus-icons`](https://github.com/element-plus/element-plus-icons)) | MIT | 293 SVG icon paths synced via `tools/sync_ep_icons.py` (`crates/ep-primitives/src/core_icons.rs`, `crates/ep-widgets/src/icons/catalog.rs`) |
| **Rune** | rev `1bdd76c` ([`anomalyco/rune`](https://github.com/anomalyco/rune)) | MIT | Native GPU rendering & UI runtime crate dependency |

---

## 1. Element Plus (`2.14.10`) — MIT License

Source: <https://github.com/element-plus/element-plus>

```text
MIT License

Copyright (c) 2020-PRESENT Element Plus

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 2. `@element-plus/icons-vue` / `@element-plus/icons-svg` (`2.3.2`) — MIT License

Source: <https://github.com/element-plus/element-plus-icons>

```text
The MIT License (MIT)

Copyright (c) 2020-PRESENT Element Plus (https://github.com/element-plus)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 3. Rune (`anomalyco/rune`) — MIT License

Source: <https://github.com/anomalyco/rune>

```text
MIT License

Copyright (c) 2026 Anomaly

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
