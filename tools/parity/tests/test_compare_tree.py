"""Unit tests for `compare_tree` and `_FALLBACK_PROBE_JS` parity harness fixes."""

from __future__ import annotations

import json
import subprocess

from parity.compare_tree import compare_trees
from parity.web_capture import _FALLBACK_PROBE_JS


def _mk_el(**overrides):
    base = {
        "id": "el-0",
        "tag": "div",
        "role": "group",
        "name": "",
        "text": "",
        "rect": [10.0, 10.0, 40.0, 32.0],
        "absRect": [10.0, 10.0, 40.0, 32.0],
        "fill": "#00000000",
        "backgroundImage": "",
        "borderColor": "#00000000",
        "borderWidths": [0.0, 0.0, 0.0, 0.0],
        "radius": 0.0,
        "shadows": [],
        "color": "#303133ff",
        "fontFamily": "Segoe UI",
        "fontSize": 14.0,
        "fontWeight": 400.0,
        "lineHeight": 20.0,
        "opacity": 1.0,
        "cursor": "auto",
        "focusVisible": False,
        "focused": False,
        "outline": "",
        "isPortal": False,
        "disabled": False,
    }
    base.update(overrides)
    return base


def test_typography_and_text_color_checked_on_leaf_text():
    web = {
        "elements": [
            _mk_el(
                id="web-1",
                tag="span",
                role="text",
                name="Hello",
                text="Hello",
                color="#303133ff",
                fontSize=14.0,
                fontWeight=500.0,
                lineHeight=20.0,
            )
        ]
    }
    rune = {
        "elements": [
            _mk_el(
                id="rune-1",
                tag="text",
                role="text",
                name="Hello",
                text="Hello",
                color="#ff0000ff",
                fontSize=16.0,
                fontWeight=700.0,
                lineHeight=24.0,
            )
        ]
    }
    res = compare_trees(web, rune, component="demo", demo="basic", scenario="static", step="static")
    cats = [f.category for f in res["findings"]]
    assert "typography" in cats
    assert any(f.category == "color" and "Text color" in f.message for f in res["findings"])


def test_border_uses_four_sides_and_skips_inset_shadow_border_false_positive():
    # Table-like border-bottom only on web matches Rune all-side border color
    web_tbl = {
        "elements": [
            _mk_el(
                id="web-td",
                tag="td",
                role="text",
                name="Date",
                text="Date",
                borderColor="#ebeef5ff",
                borderColors=["#909399ff", "#909399ff", "#ebeef5ff", "#909399ff"],
                borderWidths=[0.0, 0.0, 1.0, 0.0],
            )
        ]
    }
    rune_tbl = {
        "elements": [
            _mk_el(
                id="rune-td",
                tag="text",
                role="text",
                name="Date",
                text="Date",
                borderColor="#ebeef5ff",
                borderWidths=[1.0, 1.0, 1.0, 1.0],
            )
        ]
    }
    res_tbl = compare_trees(web_tbl, rune_tbl, component="table", demo="basic", scenario="static", step="static")
    assert not any("Border color" in f.message for f in res_tbl["findings"])

    # Inset box-shadow on web (no CSS border) vs border on Rune:
    # must NOT emit fake borderTopColor mismatch, MUST still report shadow mismatch!
    web_otp = {
        "elements": [
            _mk_el(
                id="web-otp",
                tag="input",
                role="textbox",
                name="OTP 1",
                borderColor="#00000000",
                borderWidths=[0.0, 0.0, 0.0, 0.0],
                shadows=[{"x": 0.0, "y": 0.0, "blur": 0.0, "spread": 1.0, "color": "#dcdfe6ff", "inset": True}],
            )
        ]
    }
    rune_otp = {
        "elements": [
            _mk_el(
                id="rune-otp",
                tag="text-input",
                role="text-input",
                name="OTP 1",
                borderColor="#dcdfe6ff",
                borderWidths=[1.0, 1.0, 1.0, 1.0],
                shadows=[],
            )
        ]
    }
    res_otp = compare_trees(web_otp, rune_otp, component="input-otp", demo="basic", scenario="static", step="static")
    assert not any("Border color" in f.message for f in res_otp["findings"])
    assert any("Box shadow layer count mismatch" in f.message for f in res_otp["findings"])

    # Real missing border (no inset shadow on web) MUST still emit Border color finding
    web_nob = {
        "elements": [
            _mk_el(
                id="web-nob",
                tag="div",
                role="button",
                name="OK",
                borderColor="#00000000",
                borderWidths=[0.0, 0.0, 0.0, 0.0],
                shadows=[],
            )
        ]
    }
    rune_b = {
        "elements": [
            _mk_el(
                id="rune-b",
                tag="button",
                role="button",
                name="OK",
                borderColor="#dcdfe6ff",
                borderWidths=[1.0, 1.0, 1.0, 1.0],
                shadows=[],
            )
        ]
    }
    res_nob = compare_trees(web_nob, rune_b, component="button", demo="basic", scenario="static", step="static")
    assert any("Border color" in f.message for f in res_nob["findings"])


def test_pass3_pairs_unlabeled_official_icon_button_with_accessible_rune_icon_button():
    web = {
        "elements": [
            _mk_el(
                id="web-48",
                tag="button",
                role="button",
                name="",
                text="",
                rect=[24.0, 208.0, 32.0, 32.0],
                fill="#ffffffff",
                borderColor="#dcdfe6ff",
                borderWidths=[1.0, 1.0, 1.0, 1.0],
                radius=16.0,
            )
        ]
    }
    rune = {
        "elements": [
            _mk_el(
                id="btn-circle-Search",
                tag="button",
                role="button",
                name="Search",
                text="",
                rect=[24.0, 200.0, 32.0, 32.0],
                fill="#ff0000ff",
                borderColor="#dcdfe6ff",
                borderWidths=[1.0, 1.0, 1.0, 1.0],
                radius=16.0,
            )
        ]
    }
    res = compare_trees(web, rune, component="button", demo="basic", scenario="static", step="static")
    assert res["matched_count"] == 1
    assert res["missing_count"] == 0
    assert res["extra_count"] == 0
    # Still strictly compares fill and position!
    assert any(f.category == "color" and "Fill color" in f.message for f in res["findings"])
    assert any(f.category == "layout-major" and "Relative position" in f.message for f in res["findings"])


def test_fallback_probe_js_roles_borders_shadows_and_portal():
    node_exe = "node"
    # Run the JS probe inside a tiny DOM stub in Node to verify parsing logic directly without browser startup.
    html_check_script = f"""
const probeFn = ({_FALLBACK_PROBE_JS});
function makeEl(opts) {{
  const style = Object.assign({{
    visibility: 'visible',
    display: 'block',
    opacity: '1',
    backgroundColor: 'rgba(0, 0, 0, 0)',
    backgroundImage: 'none',
    borderTopWidth: '0px',
    borderRightWidth: '0px',
    borderBottomWidth: '0px',
    borderLeftWidth: '0px',
    borderTopColor: 'rgb(96, 98, 102)',
    borderRightColor: 'rgb(96, 98, 102)',
    borderBottomColor: 'rgb(96, 98, 102)',
    borderLeftColor: 'rgb(96, 98, 102)',
    borderTopLeftRadius: '0px',
    boxShadow: 'none',
    color: 'rgb(48, 49, 51)',
    fontFamily: 'Segoe UI',
    fontSize: '14px',
    fontWeight: '400',
    lineHeight: '20px',
    cursor: 'auto',
    outline: 'none',
  }}, opts.style || {{}});
  return {{
    id: opts.id || '',
    tagName: (opts.tag || 'div').toUpperCase(),
    childNodes: (opts.directText ? [{{ nodeType: 3, textContent: opts.directText }}] : []),
    textContent: opts.textContent || opts.directText || '',
    disabled: Boolean(opts.disabled),
    _attrs: opts.attrs || {{}},
    _rect: opts.rect || {{ left: 24, top: 24, width: 40, height: 24 }},
    _style: style,
    _insideRoot: opts.insideRoot !== false,
    getAttribute(k) {{ return Object.prototype.hasOwnProperty.call(this._attrs, k) ? this._attrs[k] : null; }},
    getBoundingClientRect() {{ return this._rect; }},
    contains(other) {{ return this === other || Boolean(opts.containsRoot && other === rootEl); }},
    matches() {{ return false; }},
  }};
}}
const rootEl = makeEl({{ id: 'parity-root', rect: {{ left: 0, top: 0, width: 720, height: 560 }} }});
const els = [
  makeEl({{ id: 't1', tag: 'span', directText: 'Hello' }}),
  makeEl({{ id: 'td1', tag: 'td', directText: 'Date', style: {{ borderBottomWidth: '1px', borderBottomColor: 'rgb(235, 238, 245)' }} }}),
  makeEl({{ id: 'cb1', tag: 'input', attrs: {{ type: 'checkbox' }} }}),
  makeEl({{ id: 'rd1', tag: 'input', attrs: {{ type: 'radio' }} }}),
  makeEl({{ id: 'sw1', tag: 'div', attrs: {{ role: 'switch' }} }}),
  makeEl({{ id: 'sl1', tag: 'input', attrs: {{ type: 'range' }} }}),
  makeEl({{ id: 'tx1', tag: 'input', attrs: {{ type: 'text' }} }}),
  makeEl({{ id: 'sh1', tag: 'div', style: {{ boxShadow: 'rgb(220, 223, 230) 0px 0px 0px 1px inset, rgba(0, 0, 0, 0.12) 0px 2px 12px 0px' }} }}),
  makeEl({{ id: 'pt1', tag: 'div', attrs: {{ role: 'dialog' }}, insideRoot: false }}),
  makeEl({{ id: 'ln1', tag: 'a', directText: 'Docs' }}),
  makeEl({{ id: 'app', tag: 'div', containsRoot: true, insideRoot: false }}),
];
globalThis.getComputedStyle = (el) => el._style;
globalThis.document = {{
  activeElement: null,
  body: {{
    querySelectorAll() {{ return els; }},
  }},
  querySelector(sel) {{ return sel === '#parity-root' ? rootEl : null; }},
}};
rootEl.contains = (el) => el._insideRoot;
console.log(JSON.stringify(probeFn()));
"""
    proc = subprocess.run([node_exe, "-e", html_check_script], capture_output=True, text=True, check=True)
    by_id = {e["id"]: e for e in json.loads(proc.stdout)["elements"]}

    assert "app" not in by_id
    assert by_id["t1"]["role"] == "text"
    assert by_id["ln1"]["role"] == "link"
    assert by_id["td1"]["role"] == "text"
    assert by_id["td1"]["borderColor"] == "#ebeef5ff"
    assert by_id["td1"]["borderWidths"] == [0, 0, 1, 0]
    assert by_id["td1"]["borderColors"][2] == "#ebeef5ff"
    assert by_id["cb1"]["role"] == "checkbox"
    assert by_id["rd1"]["role"] == "radio"
    assert by_id["sw1"]["role"] == "switch"
    assert by_id["sl1"]["role"] == "slider"
    assert by_id["tx1"]["role"] == "textbox"
    assert by_id["sh1"]["shadows"] == [
        {"x": 0, "y": 0, "blur": 0, "spread": 1, "color": "#dcdfe6ff", "inset": True},
        {"x": 0, "y": 2, "blur": 12, "spread": 0, "color": "#0000001f", "inset": False},
    ]
    assert by_id["pt1"]["isPortal"] is True
    assert by_id["t1"]["isPortal"] is False
