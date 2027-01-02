#!/usr/bin/env python3
"""Syncs all official Element Plus SVG icons from `.ref/element-plus-icons/packages/svg/`
into Rust modules (`ep-primitives::core_icons` and `ep-widgets::icons::catalog`).

Zero external dependencies (Python 3.10+ stdlib only).
"""

from __future__ import annotations

import math
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def resolve_ref_root() -> Path:
    local_ref = ROOT / ".ref"
    if local_ref.exists():
        return local_ref
    try:
        common = subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "--git-common-dir"],
            text=True,
            stderr=subprocess.DEVNULL,
        ).strip()
        if common:
            common_path = Path(common)
            if not common_path.is_absolute():
                common_path = (ROOT / common_path).resolve()
            cand = common_path.parent / ".ref"
            if cand.exists():
                return cand
    except Exception:
        pass
    return local_ref


REF_ROOT = resolve_ref_root()
SVG_DIR = REF_ROOT / "element-plus-icons" / "packages" / "svg"

CORE_ICONS_RS = ROOT / "crates" / "ep-primitives" / "src" / "core_icons.rs"
CATALOG_RS = ROOT / "crates" / "ep-widgets" / "src" / "icons" / "catalog.rs"

EXPECTED_ICON_COUNT = 293

SUPPORTED_SHAPE_TAGS = frozenset(
    {"path", "circle", "rect", "line", "polygon", "polyline", "ellipse"}
)
SUPPORTED_CONTAINER_TAGS = frozenset({"svg", "g"})

# Deterministic attribute ordering for emitted SVG shape elements.
ATTR_ORDER: tuple[str, ...] = (
    "d",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "width",
    "height",
    "points",
    "fill",
    "fill-rule",
    "clip-rule",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-dasharray",
    "stroke-dashoffset",
    "opacity",
    "fill-opacity",
    "stroke-opacity",
    "transform",
)

# Compact core icon subset compiled into `ep-primitives` (without `full-icons`).
# Every entry MUST exist as `<stem>.svg` in `.ref/element-plus-icons/packages/svg/`.
CORE_ICON_STEMS: tuple[str, ...] = (
    # Requested core UI & gallery chrome icons
    "arrow-down",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "calendar",
    "caret-bottom",
    "caret-left",
    "caret-right",
    "caret-top",
    "check",
    "circle-check",
    "circle-check-filled",
    "circle-close",
    "circle-close-filled",
    "clock",
    "close",
    "copy-document",
    "d-arrow-left",
    "d-arrow-right",
    "delete",
    "document",
    "download",
    "edit",
    "expand",
    "filter",
    "fold",
    "folder",
    "hide",
    "info-filled",
    "loading",
    "menu",
    "minus",
    "moon",
    "more-filled",
    "plus",
    "question-filled",
    "refresh",
    "refresh-left",
    "refresh-right",
    "search",
    "setting",
    "sort",
    "star",
    "star-filled",
    "success-filled",
    "sunny",
    "upload",
    "view",
    "warning",
    "warning-filled",
    "zoom-in",
    "zoom-out",
    # Frequently used widget chrome icons
    "arrow-down-bold",
    "arrow-left-bold",
    "arrow-right-bold",
    "arrow-up-bold",
    "back",
    "bell",
    "bell-filled",
    "bottom",
    "circle-plus",
    "circle-plus-filled",
    "close-bold",
    "d-caret",
    "document-copy",
    "eleme",
    "element-plus",
    "folder-opened",
    "full-screen",
    "grid",
    "help",
    "help-filled",
    "link",
    "list",
    "lock",
    "moon-night",
    "more",
    "paperclip",
    "picture",
    "picture-filled",
    "rank",
    "remove",
    "remove-filled",
    "right",
    "scale-to-original",
    "select",
    "semi-select",
    "sort-down",
    "sort-up",
    "switch",
    "timer",
    "tools",
    "top",
    "unlock",
    "upload-filled",
    "user",
    "user-filled",
    "warn-triangle-filled",
)

CORE_ICON_SET = frozenset(CORE_ICON_STEMS)


def local_tag(tag: str) -> str:
    if "}" in tag:
        return tag.rsplit("}", 1)[1]
    return tag


def stem_to_const(stem: str) -> str:
    ident = re.sub(r"[^A-Za-z0-9]+", "_", stem).strip("_").upper()
    if not ident or ident[0].isdigit():
        raise ValueError(f"cannot convert SVG stem {stem!r} to a valid Rust constant name")
    return ident


def stem_to_pascal(stem: str) -> str:
    parts = [p for p in re.split(r"[^A-Za-z0-9]+", stem) if p]
    return "".join(p[:1].upper() + p[1:] for p in parts)


def rust_raw_str(s: str) -> str:
    """Wraps `s` in a Rust raw string literal with minimal `#` delimiters."""
    hashes = "#"
    while f'"{hashes}' in s:
        hashes += "#"
    return f'r{hashes}"{s}"{hashes}'


def fmt_float_rust(v: float) -> str:
    if not math.isfinite(v):
        raise ValueError(f"non-finite viewBox dimension: {v}")
    if v == int(v):
        return f"{int(v)}.0"
    return repr(v)


def xml_escape_attr(value: str) -> str:
    return (
        value.replace("&", "&amp;")
        .replace('"', "&quot;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
    )


def serialize_element(elem: ET.Element, svg_path: Path) -> str:
    tag = local_tag(elem.tag)
    if tag in SUPPORTED_SHAPE_TAGS:
        # Reject unknown child tags nested inside shape elements.
        for child in elem:
            child_tag = local_tag(child.tag)
            raise ValueError(
                f"{svg_path.name}: unhandled nested tag <{child_tag}> inside <{tag}>"
            )
        attrs: list[str] = []
        seen: set[str] = set()
        for key in ATTR_ORDER:
            if key in elem.attrib:
                attrs.append(f'{key}="{xml_escape_attr(elem.attrib[key])}"')
                seen.add(key)
        for key in sorted(elem.attrib.keys()):
            clean_key = local_tag(key)
            if key not in seen and clean_key not in ("class", "style", "p-id", "t", "id"):
                attrs.append(f'{clean_key}="{xml_escape_attr(elem.attrib[key])}"')
            elif clean_key in ("class", "style"):
                raise ValueError(
                    f"{svg_path.name}: unsupported attribute {clean_key!r} on <{tag}>"
                )
        if not attrs:
            raise ValueError(f"{svg_path.name}: empty <{tag}> element with no attributes")
        return f"<{tag} {' '.join(attrs)}/>"

    if tag == "g":
        inner = "".join(serialize_element(child, svg_path) for child in elem)
        if not inner:
            return ""
        attrs = []
        for key in ATTR_ORDER:
            if key in elem.attrib:
                attrs.append(f'{key}="{xml_escape_attr(elem.attrib[key])}"')
        for key in sorted(elem.attrib.keys()):
            if key not in ATTR_ORDER:
                clean_key = local_tag(key)
                if clean_key in ("class", "style"):
                    raise ValueError(
                        f"{svg_path.name}: unsupported attribute {clean_key!r} on <g>"
                    )
                attrs.append(f'{clean_key}="{xml_escape_attr(elem.attrib[key])}"')
        if attrs:
            return f"<g {' '.join(attrs)}>{inner}</g>"
        return f"<g>{inner}</g>"

    raise ValueError(f"{svg_path.name}: unhandled SVG tag <{tag}>")


def parse_svg(svg_path: Path) -> tuple[str, str, str, float, str]:
    """Parses one `.svg` file into `(stem, const_name, component_name, view, body)`."""
    tree = ET.parse(svg_path)
    root = tree.getroot()
    root_tag = local_tag(root.tag)
    if root_tag != "svg":
        raise ValueError(f"{svg_path.name}: root element must be <svg>, got <{root_tag}>")

    vb_raw = root.attrib.get("viewBox")
    if not vb_raw:
        raise ValueError(f"{svg_path.name}: missing viewBox attribute")
    vb_parts = re.split(r"[\s,]+", vb_raw.strip())
    if len(vb_parts) != 4:
        raise ValueError(f"{svg_path.name}: invalid viewBox {vb_raw!r}")
    min_x, min_y, width, height = (float(p) for p in vb_parts)
    if not all(math.isfinite(x) for x in (min_x, min_y, width, height)):
        raise ValueError(f"{svg_path.name}: non-finite viewBox {vb_raw!r}")
    if width <= 0.0 or height <= 0.0:
        raise ValueError(f"{svg_path.name}: non-positive viewBox dimensions {vb_raw!r}")
    if min_x != 0.0 or min_y != 0.0:
        raise ValueError(f"{svg_path.name}: non-zero viewBox origin {vb_raw!r}")
    if width != height:
        raise ValueError(f"{svg_path.name}: non-square viewBox {vb_raw!r}")

    body_parts: list[str] = []
    for child in root:
        part = serialize_element(child, svg_path)
        if part:
            body_parts.append(part)
    body = "".join(body_parts)
    if not body:
        raise ValueError(f"{svg_path.name}: parsed empty SVG body")

    stem = svg_path.stem
    const_name = stem_to_const(stem)
    component_name = stem_to_pascal(stem)
    return stem, const_name, component_name, width, body


def render_core_icons(icons: list[tuple[str, str, str, float, str]]) -> str:
    by_stem = {item[0]: item for item in icons}
    missing = sorted(CORE_ICON_SET - set(by_stem.keys()))
    if missing:
        raise ValueError(f"core icons missing from {SVG_DIR}: {', '.join(missing)}")

    core_items = [by_stem[stem] for stem in sorted(CORE_ICON_SET)]
    lines: list[str] = [
        "//! Core official Element Plus SVG icon statics used by `ep-primitives`,",
        "//! widgets, and `ElIcon`.",
        "//!",
        "//! Auto-generated from `.ref/element-plus-icons/packages/svg/`",
        "//! (`@element-plus/icons-svg` v2.3.2) via `tools/sync_ep_icons.py`.",
        "//!",
        "//! Source license: MIT License — Copyright (c) 2020-PRESENT Element Plus",
        "//! (<https://github.com/element-plus/element-plus-icons>).",
        "//! See `THIRD_PARTY_NOTICES.md` in the repository root for full license text.",
        "",
        "use rune::Icon;",
        "",
    ]
    for stem, const_name, component_name, view, body in core_items:
        lines.append(f"/// Official Element Plus `{component_name}` (`{stem}`) icon.")
        lines.append(
            f"pub static {const_name}: Icon = Icon {{ "
            f"name: {rust_raw_str(f'el-icon-{stem}')}, "
            f"view: {fmt_float_rust(view)}, "
            f"body: {rust_raw_str(body)} "
            f"}};"
        )
    lines.append("")
    return "\n".join(lines)


def render_catalog(icons: list[tuple[str, str, str, float, str]]) -> str:
    core_consts = sorted(stem_to_const(s) for s in CORE_ICON_SET)
    non_core_items = [item for item in icons if item[0] not in CORE_ICON_SET]

    lines: list[str] = [
        "//! Full catalog of all 293 official Element Plus SVG icons.",
        "//!",
        "//! Auto-generated from `.ref/element-plus-icons/packages/svg/`",
        "//! (`@element-plus/icons-svg` v2.3.2) via `tools/sync_ep_icons.py`.",
        "//!",
        "//! Source license: MIT License — Copyright (c) 2020-PRESENT Element Plus",
        "//! (<https://github.com/element-plus/element-plus-icons>).",
        "//! See `THIRD_PARTY_NOTICES.md` in the repository root for full license text.",
        "",
        "use rune::Icon;",
        "",
        f"/// Total number of official Element Plus icons in [`ALL_ICONS`].",
        f"pub const ICON_COUNT: usize = {len(icons)};",
        "",
        "/// Metadata descriptor for an official Element Plus icon (`@element-plus/icons-svg` v2.3.2).",
        "#[derive(Clone, Copy, Debug)]",
        "pub struct EpIconMeta {",
        "    /// Kebab-case SVG file stem (e.g. `\"arrow-down\"`).",
        "    pub name: &'static str,",
        "    /// Official PascalCase component name (e.g. `\"ArrowDown\"`).",
        "    pub component: &'static str,",
        "    /// Static vector icon asset (`rune::Icon`).",
        "    pub icon: &'static Icon,",
        "}",
        "",
        "// Re-export core icons from `ep-primitives` to preserve exact pointer identity.",
        "pub use ep_primitives::core_icons::{",
    ]

    # Wrap re-exports neatly.
    chunk_size = 6
    for i in range(0, len(core_consts), chunk_size):
        chunk = ", ".join(core_consts[i : i + chunk_size])
        lines.append(f"    {chunk},")
    lines.append("};")
    lines.append("")

    for stem, const_name, component_name, view, body in non_core_items:
        lines.append(f"/// Official Element Plus `{component_name}` (`{stem}`) icon.")
        lines.append(
            f"pub static {const_name}: Icon = Icon {{ "
            f"name: {rust_raw_str(f'el-icon-{stem}')}, "
            f"view: {fmt_float_rust(view)}, "
            f"body: {rust_raw_str(body)} "
            f"}};"
        )

    lines.append("")
    lines.append("/// All official Element Plus icons in deterministic sorted order.")
    lines.append("pub static ALL_ICONS: &[EpIconMeta] = &[")
    for stem, const_name, component_name, _view, _body in icons:
        lines.append(
            f'    EpIconMeta {{ name: "{stem}", component: "{component_name}", icon: &{const_name} }},'
        )
    lines.append("];")
    lines.append("")
    lines.extend(
        [
            "/// Looks up an official Element Plus icon by kebab-case name (e.g. `\"arrow-down\"`),",
            "/// internal `el-icon-*` name, or PascalCase component name (e.g. `\"ArrowDown\"`).",
            "pub fn find_icon(name: &str) -> Option<&'static EpIconMeta> {",
            '    let key = name.strip_prefix("el-icon-").unwrap_or(name);',
            "    ALL_ICONS",
            "        .iter()",
            "        .find(|m| m.name == key || m.component == key)",
            "}",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    if not SVG_DIR.is_dir():
        print(f"ERROR: SVG directory not found: {SVG_DIR}", file=sys.stderr)
        return 1

    svg_files = sorted(SVG_DIR.glob("*.svg"), key=lambda p: p.stem)
    if not svg_files:
        print(f"ERROR: no .svg files found in {SVG_DIR}", file=sys.stderr)
        return 1

    icons: list[tuple[str, str, str, float, str]] = []
    seen_consts: dict[str, str] = {}
    seen_components: dict[str, str] = {}

    for svg_path in svg_files:
        item = parse_svg(svg_path)
        stem, const_name, component_name, _view, _body = item
        if const_name in seen_consts:
            raise ValueError(
                f"Rust constant collision {const_name}: {seen_consts[const_name]} vs {stem}"
            )
        if component_name in seen_components:
            raise ValueError(
                f"Component name collision {component_name}: {seen_components[component_name]} vs {stem}"
            )
        seen_consts[const_name] = stem
        seen_components[component_name] = stem
        icons.append(item)

    if len(icons) != len(svg_files):
        print(
            f"ERROR: dropped icons! parsed={len(icons)} total={len(svg_files)}",
            file=sys.stderr,
        )
        return 1

    if len(icons) != EXPECTED_ICON_COUNT:
        print(
            f"WARNING: expected {EXPECTED_ICON_COUNT} icons, parsed {len(icons)}",
            file=sys.stderr,
        )

    CORE_ICONS_RS.parent.mkdir(parents=True, exist_ok=True)
    CATALOG_RS.parent.mkdir(parents=True, exist_ok=True)

    CORE_ICONS_RS.write_text(render_core_icons(icons), encoding="utf-8", newline="\n")
    CATALOG_RS.write_text(render_catalog(icons), encoding="utf-8", newline="\n")

    print(
        f"Synced {len(icons)} official Element Plus icons "
        f"({len(CORE_ICON_SET)} core -> {CORE_ICONS_RS.relative_to(ROOT)}, "
        f"{len(icons)} total -> {CATALOG_RS.relative_to(ROOT)})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
