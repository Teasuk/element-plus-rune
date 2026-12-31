"""Unit tests for strict Tier-1 vs `tier2-desktop` dual-track parity governance."""

from __future__ import annotations

import json
import tomllib
from pathlib import Path
from typing import Any

import pytest

from parity import cli
from parity.baselines import check_against_baseline, save_baseline
from parity.config import (
    OFFICIAL_EP_VERSION,
    REF_EXAMPLES_DIR,
    TIER1_OFFICIAL_COMPONENTS,
    find_gallery_exe,
    is_tier1_component,
)
from parity.manifest import (
    Tier2GovernanceError,
    extract_tier2_entries,
    normalize_map_entry,
    validate_manifest,
    validate_mapping,
    write_coverage_report,
)


def _sample_manifest() -> dict[str, Any]:
    return {
        "official_version": OFFICIAL_EP_VERSION,
        "wave0_components": ["button", "config-provider"],
        "p0_components": ["button", "config-provider"],
        "official_dirs": 2,
        "official_total": 4,
        "official_visible": 4,
        "rune_total": 3,
        "official": [
            {"component": "button", "demo": "basic", "title": "Basic", "iframe_height": None, "version": None, "debug": False},
            {"component": "button", "demo": "loading", "title": "Loading", "iframe_height": None, "version": None, "debug": False},
            {"component": "button", "demo": "_semantic", "title": "Semantic", "iframe_height": None, "version": None, "debug": False},
            {"component": "config-provider", "demo": "usage", "title": "Usage", "iframe_height": None, "version": None, "debug": False},
        ],
        "rune": [
            {"slug": "button", "id": "btn-basic", "title": "Basic"},
            {"slug": "button", "id": "btn-loading", "title": "Loading"},
            {"slug": "config-provider", "id": "cfg-ide-dense", "title": "IDE Dense"},
        ],
    }


def _sample_tier1_mapping() -> dict[str, Any]:
    return {
        "button": {
            "basic": "btn-basic",
            "loading": {"missing": True},
            "_semantic": {"skip": "no-css-class-model"},
        },
        "config-provider": {
            "usage": {"missing": True},
        },
    }


def test_tier1_official_components_matches_81_ep_example_dirs():
    assert len(TIER1_OFFICIAL_COMPONENTS) == 81
    assert is_tier1_component("button")
    assert is_tier1_component("config-provider")
    assert is_tier1_component("input-otp")
    assert is_tier1_component("color-picker-panel")
    assert is_tier1_component("auto-complete")
    assert is_tier1_component("Date_Picker")
    assert not is_tier1_component("desktop-density")
    assert not is_tier1_component("command-palette")

    if REF_EXAMPLES_DIR.exists():
        actual_dirs = {p.name for p in REF_EXAMPLES_DIR.iterdir() if p.is_dir()}
        assert actual_dirs == set(TIER1_OFFICIAL_COMPONENTS)


def test_find_gallery_exe_honors_cargo_target_dir(monkeypatch: pytest.MonkeyPatch, tmp_path: Path):
    monkeypatch.delenv("EP_GALLERY_EXE", raising=False)
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tmp_path))
    exe = find_gallery_exe()
    assert exe.parent.name == "test-quick"
    assert exe.parent.parent == tmp_path
    assert exe.name in {"ep-gallery.exe", "ep-gallery"}

    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    fallback = find_gallery_exe()
    assert fallback.parts[-3] == "target"
    assert fallback.parts[-2] == "test-quick"


def test_real_repo_mapping_manifest_and_baselines_pass_governance():
    entries = cli.validate_parity_governance()
    assert isinstance(entries, list)


def test_valid_tier2_desktop_entries_and_coverage_isolation(tmp_path: Path):
    man = _sample_manifest()
    base_mapping = _sample_tier1_mapping()
    cov_base = write_coverage_report(man, base_mapping, out_path=tmp_path / "cov_base.md")

    mapping_with_tier2 = {
        **_sample_tier1_mapping(),
        "tier2-desktop": {
            "desktop-density": {
                "ide-dense": {
                    "rune": "cfg-ide-dense",
                    "gallery_slug": "config-provider",
                    "verify": "headless+dx12",
                    "reason": "IdeDense 24px desktop density profile showcase",
                },
            },
            "command-palette": {
                "basic": "cmd-palette-basic",
            },
            "dock-layout/split": {
                "verify": "headless",
                "reason": "Future Tier-2 ep-desktop widget",
            },
        },
        "status-bar": {
            "track": "tier2-desktop",
            "basic": {"rune": "status-bar-basic", "verify": "dx12"},
        },
    }

    entries = extract_tier2_entries(mapping_with_tier2, manifest=man)
    assert [(e.suite, e.demo, e.rune, e.gallery_slug, e.verify) for e in entries] == [
        ("desktop-density", "ide-dense", "cfg-ide-dense", "config-provider", "headless+dx12"),
        ("command-palette", "basic", "cmd-palette-basic", None, "headless+dx12"),
        ("dock-layout", "split", None, None, "headless"),
        ("status-bar", "basic", "status-bar-basic", None, "dx12"),
    ]

    cov_path = tmp_path / "coverage.md"
    cov_with_t2 = write_coverage_report(man, mapping_with_tier2, out_path=cov_path)

    assert cov_with_t2["wave0"] == cov_base["wave0"]
    assert cov_with_t2["p0"] == cov_base["p0"]
    assert cov_with_t2["all"] == cov_base["all"]
    assert len(cov_with_t2["tier2"]) == 4

    md_text = cov_path.read_text(encoding="utf-8")
    assert "## Tier-2 Desktop Extensions (`tier2-desktop`)" in md_text
    assert "`desktop-density` | `ide-dense` | `cfg-ide-dense` | `config-provider` | `headless+dx12`" in md_text
    assert "`command-palette` | `basic` | `cmd-palette-basic`" in md_text


@pytest.mark.parametrize(
    "bad_mapping",
    [
        {"button": {"track": "tier2-desktop", "basic": "btn-basic"}},
        {"config-provider": {"tier": "tier2-desktop", "usage": "cfg-usage"}},
        {"select": {"tier2_desktop": True, "basic": "sel-basic"}},
        {"tier2-desktop": {"button": {"basic": "btn-basic"}}},
        {"tier2-desktop": {"config-provider": {"ide-dense": {"rune": "cfg-ide-dense"}}}},
        {"tier2-desktop": {"Button": {"basic": "btn-basic"}}},
        {"tier2-desktop": {"Date_Picker": {"basic": "dp-basic"}}},
        {"tier2-desktop": {"auto-complete": {"basic": "ac-basic"}}},
        {"tier2-desktop": {"button/basic": {"rune": "btn-basic"}}},
        {"tier2-desktop": {"config-provider/usage": {"rune": "cfg-usage"}}},
        {"tier2-desktop": {"button": "btn-basic"}},
        {"button": {"loading": {"skip": "tier2-desktop"}}},
        {"button": {"loading": {"track": "tier2-desktop", "rune": "btn-loading"}}},
        {"button": {"loading": {"tier": "tier2-desktop"}}},
        {"button": {"loading": {"tier2_desktop": True}}},
        {"button": {"loading": {"skip": "desktop-only"}}},
        {"button": {"loading": {"skip": "tier2"}}},
        {"config-provider": {"ide-dense": {"track": "tier2-desktop", "rune": "cfg-ide-dense"}}},
        {"tier2-desktop": {"desktop-density": {"usage": {"rune": "cfg-usage", "gallery_slug": "config-provider"}}}},
        {"tier2-desktop": {"desktop-density": {"x": {"rune": "cfg-ide-dense", "official_demo": "config-provider/usage"}}}},
        {"tier2-desktop": {"desktop-density": {"ide-dense": {"rune": "cfg-ide-dense", "verify": "playwright"}}}},
        {"tier2-desktop": {"desktop-density": {"ide-dense": {"verify": "headless+dx12"}}}},
    ],
)
def test_rejects_tier1_spoofing_and_invalid_tier2_entries(bad_mapping: dict[str, Any]):
    man = _sample_manifest()
    with pytest.raises(Tier2GovernanceError):
        validate_mapping(bad_mapping, manifest=man)
    with pytest.raises(Tier2GovernanceError):
        write_coverage_report(man, bad_mapping)


def test_validate_manifest_rejects_tier2_marker_on_official_demo():
    bad_man = _sample_manifest()
    bad_man["official"][0]["skip"] = "tier2-desktop"
    with pytest.raises(Tier2GovernanceError):
        validate_manifest(bad_man)


def test_normalize_map_entry_handles_tier2_dict():
    norm = normalize_map_entry({"rune": "cfg-ide-dense", "track": "tier2-desktop", "verify": "headless+dx12"})
    assert norm["status"] == "tier2-desktop"
    assert norm["rune"] == "cfg-ide-dense"
    assert norm["verify"] == "headless+dx12"


def test_run_parity_skips_web_playwright_for_tier2_desktop(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    man_path = tmp_path / "manifest.json"
    map_path = tmp_path / "mapping.toml"
    cov_path = tmp_path / "coverage.md"
    reports_root = tmp_path / "reports"
    baselines_dir = tmp_path / "baselines"

    man = _sample_manifest()
    man_path.write_text(json.dumps(man), encoding="utf-8")
    map_path.write_text(
        """
[button]
"basic" = "btn-basic"
"loading" = { missing = true }
"_semantic" = { skip = "no-css-class-model" }

[config-provider]
"usage" = { missing = true }

[tier2-desktop.desktop-density]
"ide-dense" = { rune = "cfg-ide-dense", gallery_slug = "config-provider", verify = "headless+dx12", reason = "IdeDense showcase" }

[tier2-desktop.future-widget]
"headless-only" = { verify = "headless", reason = "Pure headless contract" }
""".strip()
        + "\n",
        encoding="utf-8",
    )

    monkeypatch.setattr(cli, "MANIFEST_PATH", man_path)
    monkeypatch.setattr(cli, "MAPPING_PATH", map_path)
    monkeypatch.setattr(cli, "REPORTS_ROOT", reports_root)
    monkeypatch.setattr(cli, "BASELINES_DIR", baselines_dir)
    monkeypatch.setattr(cli, "write_coverage_report", lambda m, mp: write_coverage_report(m, mp, out_path=cov_path))

    class ForbiddenWebSession:
        def __enter__(self):
            raise AssertionError("WebHarnessSession must NOT be opened for Tier-2-only runs")

        def __exit__(self, *args):
            return False

    rune_calls: list[tuple[str, str]] = []

    def fake_rune_capture(slug: str, demo_id: str, steps: list[dict[str, Any]], out_dir: Path, **_kwargs):
        rune_calls.append((slug, demo_id))
        return {"demo": f"{slug}/{demo_id}", "errors": [], "captures": {"static": {"shot": "a.png", "probe": "a.json"}}}

    monkeypatch.setattr(cli, "WebHarnessSession", ForbiddenWebSession)
    monkeypatch.setattr(cli, "run_rune_scenario", fake_rune_capture)

    res = cli.run_parity(["tier2-desktop"], static_only=True)
    assert res["finding_count"] == 0
    assert rune_calls == [("config-provider", "cfg-ide-dense")]
    assert res["metrics"]["desktop-density"]["track"] == "tier2-desktop"
    assert res["metrics"]["desktop-density"]["web_skipped"] is True
    assert res["metrics"]["future-widget"]["track"] == "tier2-desktop"
    assert res["metrics"]["future-widget"]["web_skipped"] is True

    assert cli.main(["baseline", "--component", "tier2-desktop"]) == 0
    assert (baselines_dir / "desktop-density.json").exists()
    assert cli.main(["check"]) == 0
    assert cli.main(["check", "--component", "desktop-density"]) == 0
    assert cli.main(["check", "--component", "tier2-desktop"]) == 0


def test_cli_manifest_and_check_reject_tier1_spoofing_and_baseline_tampering(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
):
    man_path = tmp_path / "manifest.json"
    map_path = tmp_path / "mapping.toml"
    cov_path = tmp_path / "coverage.md"
    reports_root = tmp_path / "reports"
    baselines_dir = tmp_path / "baselines"

    man = _sample_manifest()
    man_path.write_text(json.dumps(man), encoding="utf-8")
    monkeypatch.setattr(cli, "MANIFEST_PATH", man_path)
    monkeypatch.setattr(cli, "MAPPING_PATH", map_path)
    monkeypatch.setattr(cli, "REPORTS_ROOT", reports_root)
    monkeypatch.setattr(cli, "BASELINES_DIR", baselines_dir)
    monkeypatch.setattr(cli, "build_manifest", lambda write=True: man)
    monkeypatch.setattr(cli, "write_coverage_report", lambda m, mp: write_coverage_report(m, mp, out_path=cov_path))

    map_path.write_text(
        """
[button]
"basic" = "btn-basic"
"loading" = { missing = true }

[tier2-desktop.desktop-density]
"ide-dense" = { rune = "cfg-ide-dense", gallery_slug = "config-provider", verify = "headless+dx12" }
""".strip()
        + "\n",
        encoding="utf-8",
    )
    assert cli.main(["manifest"]) == 0
    assert "## Tier-2 Desktop Extensions (`tier2-desktop`)" in cov_path.read_text(encoding="utf-8")

    map_path.write_text(
        """
[button]
"basic" = "btn-basic"
"loading" = { skip = "tier2-desktop" }
""".strip()
        + "\n",
        encoding="utf-8",
    )
    assert cli.main(["manifest"]) == 1
    assert "GOVERNANCE ERROR" in capsys.readouterr().err
    assert cli.main(["check"]) == 1
    assert "GOVERNANCE ERROR" in capsys.readouterr().err

    map_path.write_text('[button]\n"basic" = "btn-basic"\n', encoding="utf-8")
    save_baseline(
        {
            "component": "button",
            "mapped_demos": 1,
            "missing_demos": 0,
            "passed_scenarios": 1,
            "total_scenarios": 1,
            "findings": [],
        },
        baselines_dir=baselines_dir,
    )
    bad_summary = {
        "component": "button",
        "track": "tier2-desktop",
        "mapped_demos": 1,
        "missing_demos": 0,
        "passed_scenarios": 1,
        "total_scenarios": 1,
        "total_findings": 0,
        "findings_by_category": {},
    }
    with pytest.raises(Tier2GovernanceError):
        check_against_baseline(bad_summary, baselines_dir=baselines_dir)

    (baselines_dir / "button.json").write_text(json.dumps(bad_summary), encoding="utf-8")
    assert cli.main(["check"]) == 1
    assert "GOVERNANCE ERROR" in capsys.readouterr().err


def test_mapping_toml_in_repo_is_valid_and_references_real_vue_files():
    raw = tomllib.loads((Path(__file__).resolve().parents[1] / "mapping.toml").read_text(encoding="utf-8"))
    entries = validate_mapping(raw)
    assert isinstance(entries, list)
    assert "button" in raw
    assert "config-provider" in raw
    if REF_EXAMPLES_DIR.exists():
        for comp in ("button", "config-provider"):
            real_vues = {p.stem for p in (REF_EXAMPLES_DIR / comp).glob("*.vue")}
            for demo_name in raw[comp]:
                assert demo_name in real_vues, f"{comp}/{demo_name}.vue missing in .ref/element-plus"
