"""Manifest extraction, Wave 0/auto mapping generation, dual-track governance, and coverage reporting."""

from __future__ import annotations

import json
import re
import subprocess
import tomllib
from dataclasses import asdict, dataclass
from difflib import SequenceMatcher
from pathlib import Path
from typing import Any

from .config import (
    ALLOWED_TIER1_SKIP_REASONS,
    ALLOWED_TIER2_VERIFY_MODES,
    COVERAGE_PATH,
    MANIFEST_PATH,
    MAPPING_PATH,
    OFFICIAL_EP_VERSION,
    P0_COMPONENTS,
    REF_DOCS_DIR,
    REF_EXAMPLES_DIR,
    TIER1_OFFICIAL_COMPONENTS,
    TIER1_TRACK,
    TIER2_SECTION,
    TIER2_TRACK,
    WAVE0_COMPONENTS,
    canonical_component_slug,
    find_gallery_exe,
    is_tier1_component,
    is_tier2_marker,
)

DEMO_BLOCK_RE = re.compile(r":::demo[^\n]*\n([\s\S]*?):::")
DEMO_REF_RE = re.compile(r"^([a-z0-9-]+/[a-z0-9A-Z_-]+)$")
HEADING_RE = re.compile(r"^#{2,3}\s+([^\n]+)")
VERSION_SUFFIX_RE = re.compile(r"\s*\^\([^)]+\)\s*")

SKIP_SUFFIXES = ("_semantic", "style-class")

# Curated Wave 0 + Wave 1 + Wave 2 + Wave 3 + Wave 4 + Wave 5 mappings (`official_demo -> ep-gallery demo id`) matching
# real `.ref/element-plus/docs/examples/<slug>/*.vue` files verbatim.
CURATED_MAPPINGS: dict[str, dict[str, str]] = {
    "affix": {
        "basic": "basic",
        "fixed": "fixed",
        "target": "target",
    },
    "alert": {
        "basic": "basic",
        "center": "center",
        "close-button": "close-button",
        "description": "description",
        "icon": "icon",
        "icon-description": "icon-description",
        "theme": "theme",
    },
    "anchor": {
        "affix": "affix",
        "basic": "basic",
        "change": "change",
        "horizontal": "horizontal",
        "scroll": "scroll",
        "underline": "underline",
    },
    "autocomplete": {
        "autocomplete": "autocomplete",
        "autocomplete-template": "autocomplete-template",
        "custom-header-footer": "custom-header-footer",
        "custom-loading": "custom-loading",
        "remote-search": "remote-search",
    },
    "avatar": {
        "basic": "basic",
        "fallback": "fallback",
        "fit": "fit",
        "group": "group",
        "types": "types",
    },
    "backtop": {
        "basic": "basic",
        "custom": "custom",
        "target-element": "target-element",
    },
    "badge": {
        "basic": "basic",
        "customize": "customize",
        "dot": "dot",
        "max": "max",
        "offset": "offset",
    },
    "border": {
        "border": "border",
        "radius": "radius",
        "shadow": "shadow",
    },
    "breadcrumb": {
        "basic": "basic",
        "icon": "icon",
    },
    "button": {
        "basic": "basic",
        "custom": "custom",
        "disabled": "disabled",
        "group": "group",
        "icon": "icon",
        "link": "link",
        "loading": "loading",
        "size": "size",
        "tag": "tag",
        "text": "text",
    },
    "calendar": {
        "basic": "basic",
        "controller-type": "controller-type",
        "customize": "customize",
        "header": "header",
        "range": "range",
    },
    "card": {
        "basic": "basic",
        "shadow": "shadow",
        "simple": "simple",
        "with-images": "with-images",
    },
    "carousel": {
        "arrows": "arrows",
        "auto-height": "auto-height",
        "basic": "basic",
        "card": "card",
        "indicator": "indicator",
        "motion-blur": "motion-blur",
        "vertical": "vertical",
    },
    "cascader": {
        "any-level": "any-level",
        "basic": "basic",
        "check-on-click-node": "check-on-click-node",
        "clear-icon": "clear-icon",
        "clearable": "clearable",
        "custom-content": "custom-content",
        "custom-header-footer": "custom-header-footer",
        "custom-suggestion-item": "custom-suggestion-item",
        "custom-tag": "custom-tag",
        "dynamic-loading": "dynamic-loading",
        "filterable": "filterable",
        "fit-input-width": "fit-input-width",
        "last-level": "last-level",
        "multiple-selection": "multiple-selection",
        "option-disabling": "option-disabling",
        "panel": "panel",
        "show-checked-strategy": "show-checked-strategy",
        "virtual-scroll": "virtual-scroll",
    },
    "checkbox": {
        "basic": "basic",
        "button-style": "button-style",
        "disabled": "disabled",
        "grouping": "grouping",
        "intermediate": "intermediate",
        "limitation": "limitation",
        "options": "options",
        "with-border": "with-border",
    },
    "collapse": {
        "accordion": "accordion",
        "basic": "basic",
        "custom-icon": "custom-icon",
        "custom-icon-position": "custom-icon-position",
        "customization": "customization",
        "prevent-collapsing": "prevent-collapsing",
    },
    "color-picker": {
        "alpha": "alpha",
        "basic": "basic",
        "predefined-color": "predefined-color",
        "sizes": "sizes",
    },
    "color-picker-panel": {
        "alpha": "alpha",
        "basic": "basic",
        "border": "border",
        "disabled": "disabled",
        "predefined-color": "predefined-color",
    },
    "config-provider": {
        "button": "button-config",
        "card": "card",
        "dialog": "dialog",
        "empty-values": "empty-values",
        "link": "link",
        "message": "message",
        "table": "table",
        "usage": "usage",
    },
    "container": {
        "example": "example",
        "layout-ahm": "layout-ahm",
        "layout-ahmf": "layout-ahmf",
        "layout-am": "layout-am",
        "layout-ham": "layout-ham",
        "layout-hamf": "layout-hamf",
        "layout-hm": "layout-hm",
        "layout-hmf": "layout-hmf",
    },
    "descriptions": {
        "basic-usage": "basic-usage",
        "customized-style": "customized-style",
        "rowspan": "rowspan",
        "sizes": "sizes",
        "vertical-list": "vertical-list",
    },
    "date-picker": {
        "custom-content": "custom-content",
        "custom-icon": "custom-icon",
        "custom-prefix-icon": "custom-prefix-icon",
        "date-formats": "date-formats",
        "date-range": "date-range",
        "default-time": "default-time",
        "default-value": "default-value",
        "enter-date": "enter-date",
        "month-range": "month-range",
        "other-measurements": "other-measurements",
        "quarter-range": "quarter-range",
        "single-panel": "single-panel",
        "year-range": "year-range",
    },
    "date-picker-panel": {
        "all-types": "all-types",
        "basic": "basic",
        "border": "border",
        "disabled": "disabled",
    },
    "datetime-picker": {
        "custom-icon": "custom-icon",
        "date-and-time": "date-and-time",
        "date-and-time-formats": "date-and-time-formats",
        "date-and-time-formats-panel": "date-and-time-formats-panel",
        "date-and-time-range": "date-and-time-range",
        "default-time": "default-time",
        "single-panel": "single-panel",
    },
    "dialog": {
        "align-center": "align-center",
        "basic-usage": "basic-usage",
        "centered-content": "centered-content",
        "custom-animation": "custom-animation",
        "customization-content": "customization-content",
        "customization-header": "customization-header",
        "destroy-on-close": "destroy-on-close",
        "draggable-dialog": "draggable-dialog",
        "events": "events",
        "fullscreen": "fullscreen",
        "modal": "modal",
        "nested-dialog": "nested-dialog",
    },
    "divider": {
        "basic-usage": "basic-usage",
        "custom-content": "custom-content",
        "line-dashed": "line-dashed",
        "vertical-divider": "vertical-divider",
    },
    "drawer": {
        "basic-usage": "basic-usage",
        "customization-content": "customization-content",
        "customization-header": "customization-header",
        "modal": "modal",
        "nested-drawer": "nested-drawer",
        "no-title": "no-title",
        "resizable": "resizable",
    },
    "dropdown": {
        "basic-usage": "basic-usage",
        "command-event": "command-event",
        "dropdown-methods": "dropdown-methods",
        "how-to-trigger": "how-to-trigger",
        "menu-hiding-behavior": "menu-hiding-behavior",
        "placements": "placements",
        "sizes": "sizes",
        "triggering-element": "triggering-element",
        "virtual-trigger": "virtual-trigger",
    },
    "empty": {
        "basic-usage": "basic-usage",
        "bottom-content": "bottom-content",
        "custom-image": "custom-image",
        "image-size": "image-size",
    },
    "form": {
        "accessibility": "accessibility",
        "alignment": "alignment",
        "basic-form": "basic-form",
        "custom-validation": "custom-validation",
        "form-items": "form-items",
        "inline-form": "inline-form",
        "number-validate": "number-validate",
        "size-control": "size-control",
        "validation": "validation",
    },
    "image": {
        "basic-usage": "basic-usage",
        "custom-progress": "custom-progress",
        "custom-toolbar": "custom-toolbar",
        "image-preview": "image-preview",
        "lazy-load": "lazy-load",
        "load-failed": "load-failed",
        "manually-preview": "manually-preview",
        "placeholder": "placeholder",
        "viewer-placeholder": "viewer-placeholder",
    },
    "infinite-scroll": {
        "basic": "basic",
        "disable-loading": "disable-loading",
    },
    "input": {
        "auto-sizing-textarea": "auto-sizing-textarea",
        "basic": "basic",
        "clear-icon": "clear-icon",
        "clearable": "clearable",
        "count-graphemes": "count-graphemes",
        "disabled": "disabled",
        "formatter": "formatter",
        "length-limiting": "length-limiting",
        "mixed-input": "mixed-input",
        "password": "password",
        "textarea": "textarea",
        "various-size": "various-size",
        "with-icon": "with-icon",
    },
    "input-number": {
        "basic": "basic",
        "controlled": "controlled",
        "custom": "custom",
        "disabled": "disabled",
        "formatter": "formatter",
        "precision": "precision",
        "size": "size",
        "step-strictly": "step-strictly",
        "steps": "steps",
        "with-prefix-suffix": "with-prefix-suffix",
    },
    "input-otp": {
        "basic": "basic",
        "custom-length": "custom-length",
        "disabled": "disabled",
        "mask": "mask",
        "separator": "separator",
        "sizes": "sizes",
        "types": "types",
        "validator": "validator",
    },
    "input-tag": {
        "basic": "basic",
        "clear-icon": "clear-icon",
        "clearable": "clearable",
        "collapse": "collapse",
        "delimiter": "delimiter",
        "disabled": "disabled",
        "draggable": "draggable",
        "max": "max",
        "prefix-suffix": "prefix-suffix",
        "size": "size",
        "tag": "tag",
        "trigger": "trigger",
    },
    "layout": {
        "alignment": "alignment",
        "basic-layout": "basic-layout",
        "column-offset": "column-offset",
        "column-spacing": "column-spacing",
        "hybrid-layout": "hybrid-layout",
        "responsive-layout": "responsive-layout",
    },
    "link": {
        "basic": "basic",
        "disabled": "disabled",
        "underline": "underline",
        "with-icon": "with-icon",
    },
    "loading": {
        "basic": "basic",
        "customization": "customization",
        "fullscreen": "fullscreen",
    },
    "mention": {
        "basic": "basic",
        "form": "form",
        "label": "label",
        "loading": "loading",
        "prefix": "prefix",
        "props": "props",
        "textarea": "textarea",
        "whole": "whole",
    },
    "menu": {
        "basic": "basic",
        "collapse": "collapse",
        "left-and-right": "left-and-right",
        "popper-offset": "popper-offset",
        "vertical": "vertical",
    },
    "message": {
        "basic": "basic",
        "closable": "closable",
        "different-types": "types",
        "grouping": "grouping",
        "placement": "placement",
        "plain": "plain",
        "raw-html": "raw-html",
    },
    "message-box": {
        "alert": "alert",
        "centered-content": "center",
        "confirm": "confirm",
        "customization": "customized",
        "customized-icon": "customized-icon",
        "distinguishable-close-cancel": "distinguishable-close-cancel",
        "draggable": "draggable",
        "prompt": "prompt",
        "use-html": "use-html",
        "use-vnode": "use-vnode",
        "use-vnode-with-action-handlers": "use-vnode-with-action-handlers",
    },
    "notification": {
        "basic": "basic",
        "different-types": "different-types",
        "no-close": "no-close",
        "offsetting": "offsetting",
        "positioning": "positioning",
        "progress-bar": "progress-bar",
        "raw-html": "raw-html",
        "use-vnode": "use-vnode",
    },
    "page-header": {
        "additional-sections": "additional-sections",
        "basic": "basic",
        "breadcrumb": "breadcrumb",
        "complete": "complete",
        "custom-icon": "custom-icon",
        "main-content": "main-content",
        "no-icon": "no-icon",
    },
    "pagination": {
        "auto-hide-pagination": "auto-hide-pagination",
        "background-color": "background-color",
        "basic-usage": "basic-usage",
        "more-elements": "more-elements",
        "number-of-pagers": "number-of-pagers",
        "small-pagination": "small-pagination",
    },
    "popconfirm": {
        "basic-usage": "basic-usage",
        "customize": "customize",
        "placement": "placement",
        "trigger-event": "trigger-event",
    },
    "popover": {
        "basic-usage": "basic-usage",
        "directive-usage": "directive-usage",
        "nested-information": "nested-information",
        "nested-operation": "nested-operation",
        "placement": "placement",
        "virtual-triggering": "virtual-triggering",
    },
    "progress": {
        "circular-progress-bar": "circular-progress-bar",
        "custom-color": "custom-color",
        "customized-content": "customized-content",
        "dashboard-progress-bar": "dashboard-progress-bar",
        "indeterminate-progress": "indeterminate-progress",
        "internal-percentage": "internal-percentage",
        "linear-progress-bar": "linear-progress-bar",
        "striped-progress": "striped-progress",
    },
    "radio": {
        "basic-usage": "basic-usage",
        "disabled": "disabled",
        "options": "options",
        "radio-button": "radio-button",
        "radio-group": "radio-group",
        "with-borders": "with-borders",
    },
    "rate": {
        "allow-half": "allow-half",
        "basic-usage": "basic-usage",
        "clearable": "clearable",
        "more-icons": "more-icons",
        "readonly": "readonly",
        "sizes": "sizes",
        "text": "text",
    },
    "result": {
        "basic-usage": "basic-usage",
        "customized-content": "customized-content",
    },
    "scrollbar": {
        "basic-usage": "basic-usage",
        "horizontal-scroll": "horizontal-scroll",
        "infinite-scroll": "infinite-scroll",
        "manual-scroll": "manual-scroll",
        "max-height": "max-height",
        "scroll-mask": "scroll-mask",
    },
    "segmented": {
        "basic": "basic",
        "block": "block",
        "custom-content": "custom-content",
        "custom-direction": "custom-direction",
        "custom-style": "custom-style",
        "disabled": "disabled",
        "props": "props",
    },
    "select": {
        "allow-create": "allow-create",
        "basic-usage": "basic-usage",
        "clearable": "clearable",
        "custom-footer": "custom-footer",
        "custom-header": "custom-header",
        "custom-label": "custom-label",
        "custom-loading": "custom-loading",
        "custom-tag": "custom-tag",
        "custom-template": "custom-template",
        "disabled": "disabled",
        "disabled-option": "disabled-option",
        "empty-values": "empty-values",
        "filterable": "filterable",
        "grouping": "grouping",
        "multiple": "multiple",
        "options": "options",
        "remote-search": "remote-search",
        "size": "size",
        "value-key": "value-key",
    },
    "select-v2": {
        "allow-create": "allow-create",
        "basic-usage": "basic-usage",
        "clearable": "clearable",
        "custom-footer": "custom-footer",
        "custom-header": "custom-header",
        "custom-label": "custom-label",
        "custom-loading": "custom-loading",
        "custom-tag": "custom-tag",
        "custom-width": "custom-width",
        "customized-option": "customized-option",
        "disabled": "disabled",
        "empty-values": "empty-values",
        "filterable": "filterable",
        "grouping": "grouping",
        "hide-extra-tags": "hide-extra-tags",
        "multiple": "multiple",
        "props": "props",
        "remote-search": "remote-search",
        "size": "size",
        "use-valueKey": "use-valueKey",
    },
    "skeleton": {
        "animation": "animation",
        "avoiding-rendering-bouncing": "avoiding-rendering-bouncing",
        "basic-usage": "basic-usage",
        "configurable-rows": "configurable-rows",
        "customized-template": "customized-template",
        "initial-rendering-loading": "initial-rendering-loading",
        "leading-trailing-without-bouncing": "leading-trailing-without-bouncing",
        "loading-state": "loading-state",
        "rendering-with-data": "rendering-with-data",
    },
    "slider": {
        "basic-usage": "basic-usage",
        "discrete-values": "discrete-values",
        "placement": "placement",
        "range-selection": "range-selection",
        "restrict-value": "restrict-value",
        "show-marks": "show-marks",
        "sizes": "sizes",
        "slider-with-input-box": "slider-with-input-box",
        "vertical-mode": "vertical-mode",
    },
    "space": {
        "alignment": "alignment",
        "auto-wrapping": "auto-wrapping",
        "basic": "basic",
        "control-size": "control-size",
        "customized-size": "customized-size",
        "fill": "fill",
        "fill-ratio": "fill-ratio",
        "literal-type-spacer": "literal-type-spacer",
        "vertical-layout": "vertical-layout",
        "vnode-type-spacer": "vnode-type-spacer",
    },
    "splitter": {
        "basic": "basic",
        "collapsible": "collapsible",
        "disableDrag": "disable-drag",
        "lazy": "lazy",
        "size": "size",
        "vertical": "vertical",
    },
    "statistic": {
        "basic": "basic",
        "card": "card",
        "countdown": "countdown",
    },
    "steps": {
        "basic": "basic",
        "centered": "centered",
        "simple": "simple",
        "vertical": "vertical",
        "with-description": "with-description",
        "with-icon": "with-icon",
        "with-status": "with-status",
    },
    "switch": {
        "basic": "basic",
        "custom-action-icon": "custom-action-icon",
        "custom-action-slot": "custom-action-slot",
        "custom-icons": "custom-icons",
        "disabled": "disabled",
        "extended-value-types": "extended-value-types",
        "loading": "loading",
        "prevent-switching": "prevent-switching",
        "sizes": "sizes",
        "text-description": "text-description",
    },
    "table": {
        "basic": "basic",
        "check-strictly": "check-strictly",
        "custom-column": "custom-column",
        "custom-header": "custom-header",
        "custom-index": "custom-index",
        "expandable-row": "expandable-row",
        "filter": "filter",
        "fixed-column": "fixed-column",
        "fixed-column-and-group-header": "fixed-column-and-group-header",
        "fixed-column-and-header": "fixed-column-and-header",
        "fixed-header": "fixed-header",
        "fixed-header-with-fluid-header": "fixed-header-with-fluid-header",
        "grouping-header": "grouping-header",
        "multi-select": "multi-select",
        "rowspan-and-colspan": "rowspan-and-colspan",
        "show-overflow-tooltip": "show-overflow-tooltip",
        "single-select": "single-select",
        "sort": "sort",
        "striped": "striped",
        "summary": "summary",
        "table-layout": "table-layout",
        "tooltip-formatter": "tooltip-formatter",
        "tree-and-lazy": "tree-and-lazy",
        "with-border": "with-border",
        "with-status": "with-status",
    },
    "table-v2": {
        "auto-resizer": "auto-resizer",
        "basic": "basic",
        "cell-templating": "cell-templating",
        "colspan": "colspan",
        "controlled-sort": "controlled-sort",
        "cross-hovering": "cross-hovering",
        "detailed-view": "detailed-view",
        "dynamic-height": "dynamic-height",
        "empty": "empty",
        "filter": "filter",
        "fixed-columns": "fixed-columns",
        "footer": "footer",
        "grouping-header": "grouping-header",
        "inline-editing": "inline-editing",
        "manual-scroll": "manual-scroll",
        "overlay": "overlay",
        "row-class": "row-class",
        "rowspan": "rowspan",
        "selection": "selection",
        "sort": "sort",
        "spans": "spans",
        "sticky-rows": "sticky-rows",
        "tree-data": "tree-data",
    },
    "tabs": {
        "basic": "basic",
        "border-card": "border-card",
        "card-style": "card-style",
        "custom-tab": "custom-tab",
        "customized-add-button-icon": "customized-add-button-icon",
        "customized-trigger": "customized-trigger",
        "default-value": "default-value",
        "dynamic-tabs": "dynamic-tabs",
        "tab-position": "tab-position",
    },
    "tag": {
        "basic": "basic",
        "checkable": "checkable",
        "editable": "editable",
        "removable": "removable",
        "rounded": "rounded",
        "sizes": "sizes",
        "theme": "theme",
    },
    "text": {
        "basic": "basic",
        "mixed": "mixed",
        "override": "override",
        "sizes": "sizes",
        "truncated": "truncated",
    },
    "time-picker": {
        "basic": "basic",
        "basic-range": "limit-range",
        "range": "range",
    },
    "time-select": {
        "basic": "basic",
        "time-formats": "time-formats",
        "time-range": "time-range",
    },
    "timeline": {
        "basic": "basic",
        "center": "center",
        "custom-node": "custom-node",
        "custom-timestamp": "custom-timestamp",
        "mode": "mode",
        "reverse": "reverse",
    },
    "tooltip": {
        "advanced-usage": "advanced-usage",
        "animations": "animations",
        "append-to": "append-to",
        "basic": "basic",
        "controlled": "controlled",
        "html-content": "html-content",
        "rich-content": "rich-content",
        "singleton": "singleton",
        "theme": "theme",
        "virtual-trigger": "virtual-trigger",
    },
    "tour": {
        "basic": "basic",
        "indicator": "indicator",
        "mask": "mask",
        "non-modal": "non-modal",
        "placement": "placement",
        "target": "target",
    },
    "transfer": {
        "basic": "basic",
        "customizable": "customizable",
        "empty-content": "empty-content",
        "filterable": "filterable",
        "prop-alias": "prop-alias",
        "virtual-scroll": "virtual-scroll",
    },
    "transitions": {
        "collapse": "collapse",
        "fade": "fade",
        "zoom": "zoom",
    },
    "tree": {
        "accordion": "accordion",
        "basic": "basic",
        "checking-tree": "checking-tree",
        "custom-leaf": "custom-leaf",
        "custom-node-class": "custom-node-class",
        "customized-node": "customized-node",
        "default-state": "default-state",
        "disabled": "disabled",
        "draggable": "draggable",
        "filtering": "filtering",
        "multiple-times-load": "multiple-times-load",
        "selectable": "selectable",
    },
    "tree-select": {
        "basic": "basic",
        "check-strictly": "check-strictly",
        "disabled": "disabled",
        "filterable": "filterable",
        "lazy": "lazy",
        "multiple": "multiple",
        "node-key": "node-key",
        "slots": "slots",
    },
    "tree-v2": {
        "basic": "basic",
        "custom-icon": "custom-icon",
        "custom-node": "custom-node",
        "custom-node-class": "custom-node-class",
        "default-state": "default-state",
        "disabled": "disabled",
        "filter": "filter",
        "selectable": "selectable",
    },
    "typography": {
        "convention": "convention",
        "font": "font",
        "line-height": "line-height",
    },
    "upload": {
        "avatar": "avatar",
        "basic": "basic",
        "custom-thumbnail": "custom-thumbnail",
        "directory": "directory",
        "drag-and-drop": "drag-and-drop",
        "file-list": "file-list",
        "file-list-with-thumbnail": "file-list-with-thumbnail",
        "limit-cover": "limit-cover",
        "manual": "manual",
        "photo-wall": "photo-wall",
    },
    "watermark": {
        "basic": "basic",
        "custom": "custom",
        "image": "image",
        "multi-line": "multi-line",
    },
}


@dataclass
class OfficialDemo:
    component: str
    demo: str
    title: str
    iframe_height: int | None
    version: str | None
    debug: bool
    in_docs: bool = True
    source_file: str = ""


@dataclass
class RuneDemo:
    slug: str
    id: str
    title: str


class Tier2GovernanceError(ValueError):
    """Raised when `tier2-desktop` is illegally applied to Tier-1 components or official demos."""


@dataclass(frozen=True)
class Tier2DesktopEntry:
    suite: str
    demo: str
    rune: str | None
    gallery_slug: str | None = None
    verify: str = "headless+dx12"
    reason: str = "desktop-only extension"


def _parse_doc_demo_titles(docs_dir: Path | None) -> dict[str, str]:
    """Maps `<comp>/<demo>` -> heading title from Element Plus `docs/en-US/component/*.md`."""
    titles: dict[str, str] = {}
    if docs_dir is None or not docs_dir.exists():
        return titles

    for md_path in sorted(docs_dir.glob("*.md")):
        raw = md_path.read_text(encoding="utf-8", errors="ignore")
        # Track the most recent H2/H3 heading preceding each :::demo block.
        headings = [(m.start(), VERSION_SUFFIX_RE.sub("", m.group(1)).strip()) for m in HEADING_RE.finditer(raw)]
        for block in DEMO_BLOCK_RE.finditer(raw):
            pos = block.start()
            heading = ""
            for h_pos, h_text in headings:
                if h_pos < pos:
                    heading = h_text
                else:
                    break
            for ln in block.group(1).splitlines():
                m = DEMO_REF_RE.match(ln.strip())
                if m:
                    titles[m.group(1)] = heading or m.group(1).split("/", 1)[1]
    return titles


def parse_official_demos(
    ref_dir: Path = REF_EXAMPLES_DIR,
    docs_dir: Path | None = None,
) -> list[OfficialDemo]:
    """Parses all 81 `.ref/element-plus/docs/examples/` directories and their 605 `.vue` demos."""
    if not ref_dir.exists():
        return []
    resolved_docs = docs_dir
    if resolved_docs is None:
        if ref_dir == REF_EXAMPLES_DIR and REF_DOCS_DIR.exists():
            resolved_docs = REF_DOCS_DIR
        else:
            cand = ref_dir.parent / "en-US" / "component"
            resolved_docs = cand if cand.exists() else None
    doc_titles = _parse_doc_demo_titles(resolved_docs)

    out: list[OfficialDemo] = []
    for comp_dir in sorted(ref_dir.iterdir()):
        if not comp_dir.is_dir():
            continue
        comp = comp_dir.name
        for vue_path in sorted(comp_dir.glob("*.vue")):
            demo_name = vue_path.stem
            ref_key = f"{comp}/{demo_name}"
            in_docs = ref_key in doc_titles if doc_titles else True
            title = doc_titles.get(ref_key) or demo_name.replace("-", " ").title()
            out.append(
                OfficialDemo(
                    component=comp,
                    demo=demo_name,
                    title=title,
                    iframe_height=None,
                    version=None,
                    debug=False,
                    in_docs=in_docs,
                    source_file=f"docs/examples/{comp}/{vue_path.name}",
                )
            )
    return out


def fetch_rune_demos(exe: Path | None = None) -> list[RuneDemo]:
    """Invokes `ep-gallery.exe -- --list-demos` and parses its UTF-8 JSON output."""
    exe = exe or find_gallery_exe()
    if not exe.exists():
        raise FileNotFoundError(
            f"Gallery binary not found at {exe}. Build it with: "
            "cargo build -p ep-gallery --profile test-quick --features dev-knobs"
        )
    proc = subprocess.run(
        [str(exe), "--", "--list-demos"],
        capture_output=True,
        check=True,
    )
    items = json.loads(proc.stdout.decode("utf-8"))
    return [RuneDemo(slug=x["slug"], id=x["id"], title=x["title"]) for x in items]


def classify_default_skip(component: str, demo_name: str, ref_dir: Path = REF_EXAMPLES_DIR) -> str | None:
    """Returns a canonical skip reason for pure CSS-class demos without a native Rune counterpart."""
    if demo_name in CURATED_MAPPINGS.get(component, {}):
        return None
    for pat in SKIP_SUFFIXES:
        if pat in demo_name:
            return "no-css-class-model"
    # Note: Element Plus `.vue` demos with scoped `<style>` are NOT auto-skipped blindly;
    # only explicit CSS-class-only demos belong under `no-css-class-model`.
    _ = ref_dir
    return None


def _fuzzy_match_demo(
    off: OfficialDemo,
    rune_list: list[RuneDemo],
) -> str | None:
    """Best-effort initial match for official demos against registered Rune gallery demos."""
    curated = CURATED_MAPPINGS.get(off.component, {})
    if off.demo in curated:
        candidate = curated[off.demo]
        if any(r.id == candidate for r in rune_list):
            return candidate
    norm_demo = off.demo.lower().replace("_", "-")
    best_id: str | None = None
    best_score = 0.0
    for r in rune_list:
        id_tail = r.id.split("-", 1)[1] if "-" in r.id else r.id
        score = max(
            SequenceMatcher(None, norm_demo, id_tail.lower()).ratio(),
            SequenceMatcher(None, off.title.lower(), r.title.lower()).ratio() if off.title else 0.0,
        )
        if score > best_score:
            best_score = score
            best_id = r.id
    return best_id if best_score >= 0.62 else None


def build_manifest(
    write: bool = True,
    ref_dir: Path = REF_EXAMPLES_DIR,
    docs_dir: Path | None = None,
    exe: Path | None = None,
) -> dict[str, Any]:
    """Extracts official Element Plus 2.14.10 + Rune demo manifests and writes `manifest.json`."""
    official = parse_official_demos(ref_dir, docs_dir=docs_dir)
    rune_demos = fetch_rune_demos(exe)
    payload = {
        "official_version": OFFICIAL_EP_VERSION,
        "wave0_components": list(WAVE0_COMPONENTS),
        "p0_components": list(P0_COMPONENTS),
        "official_dirs": len({d.component for d in official}),
        "official_total": len(official),
        "official_visible": sum(1 for d in official if not d.debug),
        "official_doc_referenced": sum(1 for d in official if d.in_docs),
        "rune_total": len(rune_demos),
        "official": [asdict(d) for d in official],
        "rune": [asdict(d) for d in rune_demos],
    }
    if write:
        MANIFEST_PATH.parent.mkdir(parents=True, exist_ok=True)
        MANIFEST_PATH.write_text(json.dumps(payload, indent=2, ensure_ascii=False), encoding="utf-8")
    return payload


def _toml_quote(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def generate_initial_mapping(
    manifest: dict[str, Any],
    out_path: Path = MAPPING_PATH,
    ref_dir: Path = REF_EXAMPLES_DIR,
) -> dict[str, dict[str, Any]]:
    """Writes `mapping.toml` grouped by component for all official Element Plus demos."""
    rune_by_comp: dict[str, list[RuneDemo]] = {}
    for item in manifest["rune"]:
        rune_by_comp.setdefault(item["slug"], []).append(RuneDemo(**item))

    lines: list[str] = [
        f"# Mapping between official Element Plus {OFFICIAL_EP_VERSION} demos and element-plus-rune gallery demos.",
        '# Tier-1 syntax per official component: `"official-demo" = "rune-demo-id"`, `{ skip = "no-css-class-model" }`, or `{ missing = true }`.',
        '# Tier-2 desktop-only additions (never Tier-1 components/demos): `[tier2-desktop.<suite>]` with `"demo" = { rune = "rune-id", verify = "headless+dx12", reason = "..." }`.',
        "",
    ]
    parsed_map: dict[str, dict[str, Any]] = {}

    off_by_comp: dict[str, list[OfficialDemo]] = {}
    for item in manifest["official"]:
        od = OfficialDemo(**item)
        if not od.debug:
            off_by_comp.setdefault(od.component, []).append(od)

    for comp in sorted(off_by_comp.keys()):
        lines.append(f"[{comp}]")
        comp_entries: dict[str, Any] = {}
        rlist = rune_by_comp.get(comp, [])
        for od in off_by_comp[comp]:
            skip_reason = classify_default_skip(comp, od.demo, ref_dir)
            if skip_reason:
                lines.append(f"{_toml_quote(od.demo)} = {{ skip = {_toml_quote(skip_reason)} }}")
                comp_entries[od.demo] = {"skip": skip_reason}
                continue
            matched = _fuzzy_match_demo(od, rlist)
            if matched:
                if od.iframe_height:
                    lines.append(
                        f"{_toml_quote(od.demo)} = {{ rune = {_toml_quote(matched)}, iframe = {od.iframe_height} }}"
                    )
                    comp_entries[od.demo] = {"rune": matched, "iframe": od.iframe_height}
                else:
                    lines.append(f"{_toml_quote(od.demo)} = {_toml_quote(matched)}")
                    comp_entries[od.demo] = matched
            else:
                lines.append(f"{_toml_quote(od.demo)} = {{ missing = true }}")
                comp_entries[od.demo] = {"missing": True}
        lines.append("")
        parsed_map[comp] = comp_entries

    out_path.write_text("\n".join(lines), encoding="utf-8")
    return parsed_map


def load_mapping(path: Path = MAPPING_PATH) -> dict[str, dict[str, Any]]:
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _tier2_normalized(entry: dict[str, Any]) -> dict[str, Any]:
    return {
        "status": "tier2-desktop",
        "track": TIER2_TRACK,
        "rune": entry.get("rune"),
        "verify": str(entry.get("verify", "headless+dx12")),
        "reason": str(entry.get("reason", "desktop-only extension")),
        "gallery_slug": entry.get("gallery_slug"),
    }


def normalize_map_entry(entry: Any, *, default_track: str = TIER1_TRACK) -> dict[str, Any]:
    if default_track == TIER2_TRACK:
        if isinstance(entry, str):
            return _tier2_normalized({"rune": entry})
        if isinstance(entry, dict):
            if "skip" in entry:
                return {"status": "skip", "reason": entry["skip"]}
            if entry.get("missing"):
                return {"status": "missing"}
            return _tier2_normalized(entry)
        return {"status": "missing"}

    if isinstance(entry, str):
        return {"status": "mapped", "rune": entry}
    if isinstance(entry, dict):
        if (
            is_tier2_marker(entry.get("track"))
            or is_tier2_marker(entry.get("tier"))
            or entry.get("tier2_desktop") is True
        ):
            return _tier2_normalized(entry)
        if "skip" in entry:
            return {"status": "skip", "reason": entry["skip"]}
        if entry.get("missing"):
            return {"status": "missing"}
        if "rune" in entry:
            return {
                "status": "mapped",
                "rune": entry["rune"],
                "iframe": entry.get("iframe"),
            }
    return {"status": "missing"}


def _collect_official_index(
    manifest: dict[str, Any] | None = None,
    ref_dir: Path | None = None,
) -> tuple[set[str], dict[str, set[str]]]:
    official_components: set[str] = set(TIER1_OFFICIAL_COMPONENTS)
    official_demos_by_comp: dict[str, set[str]] = {}

    if manifest is not None:
        for item in manifest.get("official", []):
            comp = str(item["component"])
            demo = str(item["demo"])
            official_components.add(comp)
            official_demos_by_comp.setdefault(comp, set()).add(demo)
        return official_components, official_demos_by_comp

    if ref_dir is not None and ref_dir.exists():
        for od in parse_official_demos(ref_dir):
            official_components.add(od.component)
            official_demos_by_comp.setdefault(od.component, set()).add(od.demo)
        return official_components, official_demos_by_comp

    if MANIFEST_PATH.exists():
        try:
            loaded = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
            for item in loaded.get("official", []):
                comp = str(item["component"])
                demo = str(item["demo"])
                official_components.add(comp)
                official_demos_by_comp.setdefault(comp, set()).add(demo)
        except (OSError, json.JSONDecodeError, KeyError):
            pass

    return official_components, official_demos_by_comp


_ENTRY_META_KEYS = frozenset(
    {
        "rune",
        "verify",
        "reason",
        "gallery_slug",
        "track",
        "tier",
        "tier2_desktop",
        "skip",
        "missing",
        "iframe",
        "official_demo",
    }
)


def _looks_like_entry_dict(value: dict[str, Any]) -> bool:
    if not value:
        return False
    if any(isinstance(v, dict) for v in value.values()):
        return False
    return any(k in _ENTRY_META_KEYS for k in value.keys())


def validate_manifest(
    manifest: dict[str, Any],
    *,
    strict_all_tier1: bool = False,
) -> None:
    """Verifies `manifest.json` preserves Tier-1 official components with zero Tier-2 exemptions."""
    seen_components: set[str] = set()
    for item in manifest.get("official", []):
        if not isinstance(item, dict):
            raise Tier2GovernanceError("Malformed official demo record in manifest.")
        comp = str(item.get("component", ""))
        demo = str(item.get("demo", ""))
        seen_components.add(canonical_component_slug(comp))
        for field in ("track", "tier", "skip", "tier2_desktop"):
            if is_tier2_marker(item.get(field)):
                raise Tier2GovernanceError(
                    f"Official Tier-1 manifest entry '{comp}/{demo}' cannot carry `{TIER2_TRACK}` exemption."
                )

    if strict_all_tier1:
        missing_tier1 = sorted(TIER1_OFFICIAL_COMPONENTS - seen_components)
        if missing_tier1:
            raise Tier2GovernanceError(
                f"Manifest is missing standard Tier-1 official components: {missing_tier1}"
            )


def validate_mapping(
    mapping: dict[str, Any],
    *,
    manifest: dict[str, Any] | None = None,
    ref_dir: Path | None = None,
) -> list[Tier2DesktopEntry]:
    """Validates dual-track governance and returns all declared `tier2-desktop` entries.

    Rejects any attempt to mark a standard Tier-1 component or Tier-1 official demo as
    `tier2-desktop`, or to use non-standard skip reasons on Tier-1 components.
    """
    official_components, official_demos_by_comp = _collect_official_index(manifest, ref_dir)
    tier2_entries: list[Tier2DesktopEntry] = []

    def _validate_tier2_entry(suite: str, demo: str, raw_entry: Any) -> Tier2DesktopEntry:
        if is_tier1_component(suite, official_components):
            raise Tier2GovernanceError(
                f"Standard Tier-1 component '{suite}' cannot be marked or grouped as `{TIER2_TRACK}`."
            )
        if isinstance(raw_entry, dict):
            if "official_demo" in raw_entry:
                raise Tier2GovernanceError(
                    f"Tier-2 entry '{suite}/{demo}' cannot override official Tier-1 demo '{raw_entry['official_demo']}'."
                )
            if "skip" in raw_entry or raw_entry.get("missing"):
                raise Tier2GovernanceError(
                    f"Tier-2 entry '{suite}/{demo}' cannot use Tier-1 `skip` or `missing` markers."
                )
            for key in ("track", "tier"):
                if key in raw_entry and not is_tier2_marker(raw_entry[key]):
                    raise Tier2GovernanceError(
                        f"Tier-2 entry '{suite}/{demo}' has invalid `{key}` value {raw_entry[key]!r}."
                    )
            gallery_slug = raw_entry.get("gallery_slug")
            if gallery_slug is not None:
                gs_str = str(gallery_slug).strip()
                if not gs_str:
                    raise Tier2GovernanceError(f"Tier-2 entry '{suite}/{demo}' has empty `gallery_slug`.")
                gs_canon = canonical_component_slug(gs_str)
                off_demos = (
                    official_demos_by_comp.get(gs_str, set())
                    | official_demos_by_comp.get(gs_canon, set())
                )
                if demo in off_demos:
                    raise Tier2GovernanceError(
                        f"Tier-2 entry '{suite}/{demo}' cannot claim official Tier-1 demo '{gs_str}/{demo}'."
                    )

        norm = normalize_map_entry(raw_entry, default_track=TIER2_TRACK)
        verify = str(norm.get("verify") or "headless+dx12").strip().lower()
        if verify not in ALLOWED_TIER2_VERIFY_MODES:
            raise Tier2GovernanceError(
                f"Tier-2 entry '{suite}/{demo}' has invalid `verify` mode '{verify}'; "
                f"expected one of {sorted(ALLOWED_TIER2_VERIFY_MODES)}."
            )
        rune_id_raw = norm.get("rune")
        rune_id = str(rune_id_raw).strip() if isinstance(rune_id_raw, str) and rune_id_raw.strip() else None
        if verify != "headless" and not rune_id:
            raise Tier2GovernanceError(
                f"Tier-2 entry '{suite}/{demo}' requires a non-empty `rune` demo ID (or `verify = \"headless\"`)."
            )
        gallery_slug_val = norm.get("gallery_slug")
        return Tier2DesktopEntry(
            suite=suite,
            demo=demo,
            rune=rune_id,
            gallery_slug=str(gallery_slug_val).strip() if gallery_slug_val else None,
            verify=verify,
            reason=str(norm.get("reason") or "desktop-only extension"),
        )

    for comp, comp_val in mapping.items():
        if comp == TIER2_SECTION:
            if not isinstance(comp_val, dict):
                raise Tier2GovernanceError(f"`[{TIER2_SECTION}]` must be a TOML table.")
            for sub_key, sub_val in comp_val.items():
                if isinstance(sub_val, dict) and not _looks_like_entry_dict(sub_val):
                    if is_tier1_component(sub_key, official_components):
                        raise Tier2GovernanceError(
                            f"Standard Tier-1 component '{sub_key}' cannot be declared under `[{TIER2_SECTION}.{sub_key}]`."
                        )
                    for d_key, d_val in sub_val.items():
                        tier2_entries.append(_validate_tier2_entry(sub_key, str(d_key), d_val))
                else:
                    if "/" in str(sub_key):
                        suite_name, demo_name = str(sub_key).split("/", 1)
                    else:
                        if is_tier1_component(str(sub_key), official_components):
                            raise Tier2GovernanceError(
                                f"Standard Tier-1 component '{sub_key}' cannot be declared under `[{TIER2_SECTION}]`."
                            )
                        suite_name, demo_name = TIER2_SECTION, str(sub_key)
                    tier2_entries.append(_validate_tier2_entry(suite_name, demo_name, sub_val))
            continue

        if not isinstance(comp_val, dict):
            raise Tier2GovernanceError(f"Mapping section `[{comp}]` must be a TOML table.")

        section_marked_tier2 = (
            is_tier2_marker(comp_val.get("track"))
            or is_tier2_marker(comp_val.get("tier"))
            or comp_val.get("tier2_desktop") is True
        )
        if section_marked_tier2:
            if is_tier1_component(comp, official_components):
                raise Tier2GovernanceError(
                    f"Standard Tier-1 component '{comp}' cannot be marked as `{TIER2_TRACK}`."
                )
            for d_key, d_val in comp_val.items():
                if d_key in {"track", "tier", "tier2_desktop", "reason", "verify"}:
                    continue
                tier2_entries.append(_validate_tier2_entry(comp, str(d_key), d_val))
            continue

        comp_is_tier1 = is_tier1_component(comp, official_components)
        off_demos_for_comp = (
            official_demos_by_comp.get(comp, set())
            | official_demos_by_comp.get(canonical_component_slug(comp), set())
        )
        for d_key, d_val in comp_val.items():
            if d_key in {"track", "tier", "tier2_desktop"} and is_tier2_marker(d_val):
                if comp_is_tier1:
                    raise Tier2GovernanceError(
                        f"Standard Tier-1 component '{comp}' cannot be marked as `{TIER2_TRACK}`."
                    )
                continue

            norm = normalize_map_entry(d_val)
            if norm["status"] == "tier2-desktop":
                if comp_is_tier1 or d_key in off_demos_for_comp:
                    raise Tier2GovernanceError(
                        f"Standard Tier-1 component/demo '{comp}/{d_key}' cannot be exempted as `{TIER2_TRACK}`."
                    )
                tier2_entries.append(_validate_tier2_entry(comp, str(d_key), d_val))
            elif norm["status"] == "skip":
                reason = str(norm.get("reason") or "").strip()
                if (
                    is_tier2_marker(reason)
                    or "desktop" in reason.lower()
                    or reason not in ALLOWED_TIER1_SKIP_REASONS
                ):
                    raise Tier2GovernanceError(
                        f"Tier-1 demo '{comp}/{d_key}' uses forbidden skip reason '{reason}'. "
                        f"Allowed Tier-1 skip reasons: {sorted(ALLOWED_TIER1_SKIP_REASONS)}."
                    )

    return tier2_entries


def extract_tier2_entries(
    mapping: dict[str, Any],
    *,
    manifest: dict[str, Any] | None = None,
    ref_dir: Path | None = None,
) -> list[Tier2DesktopEntry]:
    """Validates `mapping` and returns all declared `tier2-desktop` entries."""
    return validate_mapping(mapping, manifest=manifest, ref_dir=ref_dir)


def write_coverage_report(
    manifest: dict[str, Any],
    mapping: dict[str, dict[str, Any]],
    out_path: Path = COVERAGE_PATH,
) -> dict[str, Any]:
    """Generates `coverage.md` and returns aggregate Tier-1 Wave0/P0/All stats and Tier-2 entries."""
    validate_manifest(manifest, strict_all_tier1=False)
    tier2_entries = validate_mapping(mapping, manifest=manifest)

    off_by_comp: dict[str, list[OfficialDemo]] = {}
    for item in manifest["official"]:
        od = OfficialDemo(**item)
        if not od.debug:
            off_by_comp.setdefault(od.component, []).append(od)

    rune_counts: dict[str, int] = {}
    for item in manifest["rune"]:
        rune_counts[item["slug"]] = rune_counts.get(item["slug"], 0) + 1

    rows: list[dict[str, Any]] = []
    for comp in sorted(off_by_comp.keys()):
        demos = off_by_comp[comp]
        comp_map = mapping.get(comp, {})
        mapped = 0
        missing = 0
        skipped = 0
        skip_reasons: set[str] = set()
        for od in demos:
            st = normalize_map_entry(comp_map.get(od.demo, {"missing": True}))
            if st["status"] == "mapped":
                mapped += 1
            elif st["status"] == "skip":
                skipped += 1
                skip_reasons.add(str(st["reason"]))
            else:
                missing += 1
        denom = mapped + missing
        pct = (100.0 * mapped / denom) if denom else 100.0
        rows.append(
            {
                "component": comp,
                "wave0": comp in WAVE0_COMPONENTS,
                "p0": comp in P0_COMPONENTS,
                "official_visible": len(demos),
                "rune_demos": rune_counts.get(comp, 0),
                "mapped": mapped,
                "missing": missing,
                "skipped": skipped,
                "coverage_pct": pct,
                "skip_reasons": sorted(skip_reasons),
            }
        )

    wave0_rows = [r for r in rows if r["wave0"]]
    p0_rows = [r for r in rows if r["p0"]]

    def agg(sub: list[dict[str, Any]]) -> tuple[int, int, int, int, float]:
        vis = sum(r["official_visible"] for r in sub)
        mp = sum(r["mapped"] for r in sub)
        ms = sum(r["missing"] for r in sub)
        sk = sum(r["skipped"] for r in sub)
        pct = (100.0 * mp / (mp + ms)) if (mp + ms) else 100.0
        return vis, mp, ms, sk, pct

    wave0_agg = agg(wave0_rows)
    p0_agg = agg(p0_rows)
    all_agg = agg(rows)

    md: list[str] = [
        f"# Official Element Plus {OFFICIAL_EP_VERSION} Demo Coverage (`coverage.md`)",
        "",
        f"- **Wave 0 ({len(wave0_rows)} components)**: Official visible `{wave0_agg[0]}`, Mapped `{wave0_agg[1]}`, Missing `{wave0_agg[2]}`, Skipped `{wave0_agg[3]}`, Coverage **`{wave0_agg[4]:.1f}%`** *(excl. skipped)*",
        f"- **P0 Batch ({len(p0_rows)} components)**: Official visible `{p0_agg[0]}`, Mapped `{p0_agg[1]}`, Missing `{p0_agg[2]}`, Skipped `{p0_agg[3]}`, Coverage **`{p0_agg[4]:.1f}%`** *(excl. skipped)*",
        f"- **All Components ({len(rows)} official dirs)**: Official visible `{all_agg[0]}`, Mapped `{all_agg[1]}`, Missing `{all_agg[2]}`, Skipped `{all_agg[3]}`, Coverage **`{all_agg[4]:.1f}%`** *(excl. skipped)*",
        "",
        "## P0 Components",
        "",
        "| Component | Official Visible | Rune Demos | Mapped | Missing | Skipped | Coverage | Skip Reasons |",
        "|---|---:|---:|---:|---:|---:|---:|---|",
    ]
    for r in p0_rows:
        md.append(
            f"| `{r['component']}` | {r['official_visible']} | {r['rune_demos']} | {r['mapped']} | {r['missing']} | {r['skipped']} | {r['coverage_pct']:.1f}% | {', '.join(r['skip_reasons']) or '-'} |"
        )
    md += [
        "",
        "## All Components",
        "",
        "| Component | Batch | Official Visible | Rune Demos | Mapped | Missing | Skipped | Coverage |",
        "|---|---|---:|---:|---:|---:|---:|---:|",
    ]
    for r in rows:
        b = "Wave 0" if r["wave0"] else ("P0" if r["p0"] else "-")
        md.append(
            f"| `{r['component']}` | {b} | {r['official_visible']} | {r['rune_demos']} | {r['mapped']} | {r['missing']} | {r['skipped']} | {r['coverage_pct']:.1f}% |"
        )

    if tier2_entries:
        md += [
            "",
            "## Tier-2 Desktop Extensions (`tier2-desktop`)",
            "",
            f"- **Tier-2 Desktop Entries (`{len(tier2_entries)}`)**: Exempt from Web Playwright comparison (verified via headless `Runtime` + DX12 snapshots; excluded from Tier-1 official coverage metrics above).",
            "",
            "| Suite | Demo | Rune Demo | Gallery Slug | Verification | Reason |",
            "|---|---|---|---|---|---|",
        ]
        for t2 in tier2_entries:
            md.append(
                f"| `{t2.suite}` | `{t2.demo}` | `{t2.rune or '-'}` | `{t2.gallery_slug or '-'}` | `{t2.verify}` | {t2.reason} |"
            )

    out_path.write_text("\n".join(md) + "\n", encoding="utf-8")
    return {
        "wave0": wave0_agg,
        "p0": p0_agg,
        "all": all_agg,
        "rows": rows,
        "tier2": [asdict(e) for e in tier2_entries],
    }
