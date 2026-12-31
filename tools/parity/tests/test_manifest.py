"""Unit tests for Element Plus 2.14.10 manifest parsing and mapping normalization."""

from parity.config import REF_EXAMPLES_DIR
from parity.manifest import classify_default_skip, normalize_map_entry, parse_official_demos


def test_parse_official_demos_covers_all_81_dirs_and_605_vues():
    if not REF_EXAMPLES_DIR.exists():
        return
    demos = parse_official_demos()
    dirs = {d.component for d in demos}
    assert len(dirs) == 81
    assert len(demos) == 605

    btn_demos = {d.demo for d in demos if d.component == "button"}
    assert {"basic", "custom", "disabled", "group", "icon", "link", "loading", "size", "tag", "text"} == btn_demos

    cfg_demos = {d.demo for d in demos if d.component == "config-provider"}
    assert {"button", "card", "dialog", "empty-values", "link", "message", "table", "usage"} == cfg_demos

    btn_basic = next(d for d in demos if d.component == "button" and d.demo == "basic")
    assert btn_basic.in_docs is True
    assert btn_basic.source_file == "docs/examples/button/basic.vue"


def test_classify_skip_only_flags_css_class_demos():
    assert classify_default_skip("button", "_semantic") == "no-css-class-model"
    assert classify_default_skip("button", "style-class") == "no-css-class-model"
    assert classify_default_skip("button", "basic") is None
    assert classify_default_skip("button", "custom") is None


def test_normalize_map_entry_variants():
    assert normalize_map_entry("btn-basic") == {"status": "mapped", "rune": "btn-basic"}
    assert normalize_map_entry({"rune": "anchor-vert", "iframe": 200}) == {
        "status": "mapped",
        "rune": "anchor-vert",
        "iframe": 200,
    }
    assert normalize_map_entry({"skip": "no-css-class-model"}) == {
        "status": "skip",
        "reason": "no-css-class-model",
    }
    assert normalize_map_entry({"missing": True}) == {"status": "missing"}
