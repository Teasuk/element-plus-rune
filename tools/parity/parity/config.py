"""Shared paths, component batches, dual-track parity governance constants, and thresholds."""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path
from typing import Any

TOOLS_PARITY_DIR = Path(__file__).resolve().parents[1]
REPO_ROOT = TOOLS_PARITY_DIR.parents[1]


def _find_repo_or_worktree_path(rel_path: Path, repo_root: Path = REPO_ROOT) -> Path:
    """Resolves a `.ref/...` path against `repo_root` or a git worktree's main checkout."""
    direct = repo_root / rel_path
    if direct.exists():
        return direct

    git_entry = repo_root / ".git"
    if git_entry.is_file():
        try:
            raw = git_entry.read_text(encoding="utf-8", errors="ignore").strip()
            if raw.lower().startswith("gitdir:"):
                gitdir = Path(raw.split(":", 1)[1].strip())
                if not gitdir.is_absolute():
                    gitdir = (repo_root / gitdir).resolve()
                common_file = gitdir / "commondir"
                if common_file.is_file():
                    common_raw = common_file.read_text(encoding="utf-8", errors="ignore").strip()
                    common_dir = (gitdir / common_raw).resolve()
                    main_root = common_dir.parent
                    wt_cand = main_root / rel_path
                    if wt_cand.exists():
                        return wt_cand
        except OSError:
            pass

    return direct


def _resolve_ref_examples_dir(repo_root: Path = REPO_ROOT) -> Path:
    """Resolves `.ref/element-plus/docs/examples`, including git worktree parent repos."""
    override = os.environ.get("EP_REF_EXAMPLES_DIR")
    if override:
        cand = Path(override)
        if cand.exists():
            return cand
    return _find_repo_or_worktree_path(Path(".ref") / "element-plus" / "docs" / "examples", repo_root)


def _resolve_ref_docs_dir(repo_root: Path = REPO_ROOT) -> Path:
    """Resolves `.ref/element-plus/docs/en-US/component`, including git worktree parent repos."""
    override = os.environ.get("EP_REF_DOCS_DIR")
    if override:
        cand = Path(override)
        if cand.exists():
            return cand
    return _find_repo_or_worktree_path(
        Path(".ref") / "element-plus" / "docs" / "en-US" / "component",
        repo_root,
    )


OFFICIAL_EP_VERSION = "2.14.10"
REF_EXAMPLES_DIR = _resolve_ref_examples_dir()
REF_DOCS_DIR = _resolve_ref_docs_dir()
# Compatibility alias pointing at the official examples directory.
REF_COMPONENTS_DIR = REF_EXAMPLES_DIR

WEB_DIR = TOOLS_PARITY_DIR / "web"
SCENARIOS_DIR = TOOLS_PARITY_DIR / "scenarios"
BASELINES_DIR = TOOLS_PARITY_DIR / "baselines"
MANIFEST_PATH = TOOLS_PARITY_DIR / "manifest.json"
MAPPING_PATH = TOOLS_PARITY_DIR / "mapping.toml"
COVERAGE_PATH = TOOLS_PARITY_DIR / "coverage.md"
REPORTS_ROOT = REPO_ROOT / "reports" / "parity"

# Dual-track parity governance constants:
# - Tier-1 (`tier1-official`): All 81 official Element Plus 2.14.10
#   `.ref/element-plus/docs/examples/` directories (605 `.vue` demos).
# - Tier-2 (`tier2-desktop`): Strictly reserved for future native desktop-only extensions
#   (e.g., `IdeDense` showcases or `ep-desktop` / `ep-pro-kit` widgets) that skip Web
#   Playwright pixel diffs and are verified via headless `Runtime` / `RuneTestHarness` tests
#   and DX12 `--snap` captures.
TIER1_TRACK = "tier1-official"
TIER2_TRACK = "tier2-desktop"
TIER2_SECTION = "tier2-desktop"

ALLOWED_TIER1_SKIP_REASONS: frozenset[str] = frozenset({"no-css-class-model"})
ALLOWED_TIER2_VERIFY_MODES: frozenset[str] = frozenset({"headless", "dx12", "headless+dx12"})

# Canonical frozen set of all 81 official `.ref/element-plus/docs/examples/` directories
# (Element Plus 2.14.10) so Tier-1 spoofing is rejected even when `.ref/` or `manifest.json`
# is unavailable.
TIER1_OFFICIAL_COMPONENTS: frozenset[str] = frozenset(
    {
        "affix",
        "alert",
        "anchor",
        "autocomplete",
        "avatar",
        "backtop",
        "badge",
        "border",
        "breadcrumb",
        "button",
        "calendar",
        "card",
        "carousel",
        "cascader",
        "checkbox",
        "collapse",
        "color-picker",
        "color-picker-panel",
        "config-provider",
        "container",
        "date-picker",
        "date-picker-panel",
        "datetime-picker",
        "descriptions",
        "dialog",
        "divider",
        "drawer",
        "dropdown",
        "empty",
        "form",
        "image",
        "infinite-scroll",
        "input",
        "input-number",
        "input-otp",
        "input-tag",
        "layout",
        "link",
        "loading",
        "mention",
        "menu",
        "message",
        "message-box",
        "notification",
        "page-header",
        "pagination",
        "popconfirm",
        "popover",
        "progress",
        "radio",
        "rate",
        "result",
        "scrollbar",
        "segmented",
        "select",
        "select-v2",
        "skeleton",
        "slider",
        "space",
        "splitter",
        "statistic",
        "steps",
        "switch",
        "table",
        "table-v2",
        "tabs",
        "tag",
        "text",
        "time-picker",
        "time-select",
        "timeline",
        "tooltip",
        "tour",
        "transfer",
        "transitions",
        "tree",
        "tree-select",
        "tree-v2",
        "typography",
        "upload",
        "watermark",
    }
)

TIER1_COMPONENT_ALIASES: dict[str, str] = {
    "auto-complete": "autocomplete",
    "date-time-picker": "datetime-picker",
    "mentions": "mention",
    "messagebox": "message-box",
}


def canonical_component_slug(slug: str) -> str:
    """Normalizes casing/underscores and known slug aliases."""
    norm = slug.strip().lower().replace("_", "-")
    return TIER1_COMPONENT_ALIASES.get(norm, norm)


def is_tier1_component(
    slug: str,
    official_components: set[str] | frozenset[str] | None = None,
) -> bool:
    """Returns `True` if `slug` names any official Element Plus 2.14.10 Tier-1 directory."""
    raw_norm = slug.strip().lower().replace("_", "-")
    canon = canonical_component_slug(slug)
    pool = set(TIER1_OFFICIAL_COMPONENTS)
    if official_components:
        pool.update(canonical_component_slug(c) for c in official_components)
        pool.update(c.strip().lower().replace("_", "-") for c in official_components)
    return raw_norm in pool or canon in pool


def is_tier2_marker(value: Any) -> bool:
    """Detects explicit or disguised `tier2-desktop` markers on strings/entries."""
    if isinstance(value, bool):
        return value
    if not isinstance(value, str):
        return False
    norm = value.strip().lower().replace("_", "-")
    return norm == TIER2_TRACK or "tier2-desktop" in norm or norm == "tier2"


WAVE0_COMPONENTS: tuple[str, ...] = (
    "button",
    "config-provider",
)

P0_COMPONENTS: tuple[str, ...] = (
    "button",
    "config-provider",
    "input",
    "select",
    "checkbox",
    "radio",
    "switch",
    "tabs",
    "menu",
    "anchor",
    "dropdown",
    "dialog",
    "tooltip",
    "popover",
    "splitter",
    "color-picker",
    "loading",
)

BATCHES: dict[str, tuple[str, ...]] = {
    "wave0": WAVE0_COMPONENTS,
    "p0": P0_COMPONENTS,
}

DEFAULT_VIEWPORT: tuple[int, int] = (720, 560)
DEFAULT_SCALE: int = 2
STAGE_PADDING_PX: float = 24.0


def find_gallery_exe() -> Path:
    """Returns the `--profile test-quick` `ep-gallery.exe` binary without touching `debug`.

    Resolution order:
    1. `$EP_GALLERY_EXE` (if set and exists)
    2. `$CARGO_TARGET_DIR/test-quick/ep-gallery.exe` (if `$CARGO_TARGET_DIR` is set)
    3. `<repo>/target/test-quick/ep-gallery.exe`
    """
    exe_name = "ep-gallery.exe" if os.name == "nt" else "ep-gallery"
    override = os.environ.get("EP_GALLERY_EXE")
    if override:
        p = Path(override)
        if p.exists():
            return p

    cargo_target = os.environ.get("CARGO_TARGET_DIR")
    if cargo_target:
        return Path(cargo_target) / "test-quick" / exe_name
    return REPO_ROOT / "target" / "test-quick" / exe_name


@dataclass(frozen=True)
class Thresholds:
    color_delta_e: float = 2.0
    shadow_color_delta_e: float = 3.0
    size_px: float = 1.0
    pos_px: float = 2.0
    radius_px: float = 0.5
    border_width_px: float = 0.5
    line_height_px: float = 1.0
    shadow_px: float = 1.0
    motion_duration_pct: float = 0.15
    motion_curve_rmse: float = 0.08
    pixel_gt8_pct: float = 3.0


THRESHOLDS = Thresholds()
