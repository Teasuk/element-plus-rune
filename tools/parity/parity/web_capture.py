"""Playwright + local Vite harness capture for official Element Plus 2.14.10 demos."""

from __future__ import annotations

import json
import os
import re
import socket
import subprocess
import time
import urllib.request
from contextlib import AbstractContextManager
from pathlib import Path
from typing import TYPE_CHECKING, Any

from .config import DEFAULT_SCALE, DEFAULT_VIEWPORT, WEB_DIR

if TYPE_CHECKING:
    from playwright.sync_api import Browser, BrowserContext, Locator, Page, Playwright

ROLE_TO_ARIA: dict[str, str] = {
    "button": "button",
    "link": "link",
    "tab": "tab",
    "checkbox": "checkbox",
    "radio": "radio",
    "switch": "switch",
    "textbox": "textbox",
    "text-input": "textbox",
    "menuitem": "menuitem",
    "option": "option",
    "slider": "slider",
    "dialog": "dialog",
}

_FALLBACK_PROBE_JS = r"""() => {
  const root = document.querySelector('#parity-root') || document.body;
  const rr = root.getBoundingClientRect();
  const rgbToHex8 = (str) => {
    if (!str || str === 'transparent') return '#00000000';
    const m = str.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([0-9.]+))?\)/);
    if (!m) return '#00000000';
    const h = (n) => Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, '0');
    const a = m[4] === undefined ? 255 : Math.round(parseFloat(m[4]) * 255);
    return `#${h(+m[1])}${h(+m[2])}${h(+m[3])}${h(a)}`;
  };
  const nodes = root.querySelectorAll('button,a,input,textarea,select,[role],span,p,div,h1,h2,h3,h4,label');
  const elements = [];
  let idx = 0;
  for (const el of nodes) {
    if (el.id === 'parity-root') continue;
    const r = el.getBoundingClientRect();
    if (r.width <= 0.1 || r.height <= 0.1) continue;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || cs.display === 'none' || parseFloat(cs.opacity) <= 0.001) continue;
    const tag = el.tagName.toLowerCase();
    const role = el.getAttribute('role') || (tag === 'button' ? 'button' : tag === 'a' ? 'link' : tag === 'input' ? 'textbox' : 'group');
    const directText = Array.from(el.childNodes).filter(n => n.nodeType === 3).map(n => n.textContent || '').join(' ').trim();
    const fill = rgbToHex8(cs.backgroundColor);
    const borderColor = rgbToHex8(cs.borderTopColor);
    const bw = [parseFloat(cs.borderTopWidth) || 0, parseFloat(cs.borderRightWidth) || 0, parseFloat(cs.borderBottomWidth) || 0, parseFloat(cs.borderLeftWidth) || 0];
    if (role === 'group' && !directText && fill.endsWith('00') && bw.every(v => v === 0)) continue;
    elements.push({
      id: el.id || `web-${idx++}`,
      tag,
      role,
      name: (el.getAttribute('aria-label') || el.textContent || '').trim(),
      text: directText,
      rect: [+(r.left - rr.left).toFixed(2), +(r.top - rr.top).toFixed(2), +r.width.toFixed(2), +r.height.toFixed(2)],
      absRect: [+r.left.toFixed(2), +r.top.toFixed(2), +r.width.toFixed(2), +r.height.toFixed(2)],
      fill,
      backgroundImage: cs.backgroundImage || '',
      borderColor,
      borderWidths: bw,
      radius: parseFloat(cs.borderTopLeftRadius) || 0,
      shadows: [],
      color: rgbToHex8(cs.color),
      fontFamily: cs.fontFamily || '',
      fontSize: parseFloat(cs.fontSize) || 14,
      fontWeight: parseFloat(cs.fontWeight) || 400,
      lineHeight: parseFloat(cs.lineHeight) || (parseFloat(cs.fontSize) || 14) * 1.4,
      opacity: parseFloat(cs.opacity) || 1,
      cursor: cs.cursor || 'auto',
      focusVisible: (() => { try { return el.matches(':focus-visible'); } catch { return false; } })(),
      focused: document.activeElement === el,
      outline: cs.outline || '',
      isPortal: false,
      disabled: Boolean(el.disabled || el.getAttribute('aria-disabled') === 'true'),
    });
  }
  return { rootRect: [+rr.left.toFixed(2), +rr.top.toFixed(2), +rr.width.toFixed(2), +rr.height.toFixed(2)], scrollTop: root.scrollTop || 0, elements };
}"""


def _find_free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return int(s.getsockname()[1])


def _wait_http_ok(url: str, timeout_s: float = 20.0) -> None:
    deadline = time.monotonic() + timeout_s
    last_err: Exception | None = None
    while time.monotonic() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=1.0) as resp:
                if resp.status == 200:
                    return
        except Exception as exc:  # noqa: BLE001
            last_err = exc
            time.sleep(0.15)
    raise RuntimeError(f"Vite preview server did not become ready at {url}: {last_err}")


def _resolve_locator(page: Page, spec: dict[str, Any] | str) -> Locator | None:
    if spec == "scroller" or (isinstance(spec, dict) and spec.get("target") == "scroller"):
        loc = page.locator("#parity-iframe-box")
        if loc.count() > 0:
            return loc.first
        return page.locator("#parity-root").first
    if isinstance(spec, str):
        spec = {"text": spec}

    idx = int(spec.get("index", 0))
    if spec.get("web_selector"):
        loc = page.locator(str(spec["web_selector"]))
        if loc.count() > idx:
            return loc.nth(idx)
        return None

    role = ROLE_TO_ARIA.get(str(spec.get("role", "")).lower())
    txt = str(spec.get("text", "")).strip()
    if role and txt:
        loc = page.get_by_role(role, name=txt)
        if loc.count() > idx:
            return loc.nth(idx)
    if txt:
        loc = page.locator("#parity-root, body > div").get_by_text(txt, exact=False)
        if loc.count() > idx:
            return loc.nth(idx)
    if role:
        loc = page.get_by_role(role)
        if loc.count() > idx:
            return loc.nth(idx)
    return None


def _locator_center(loc: Locator) -> tuple[float, float] | None:
    box = loc.bounding_box()
    if not box or box["width"] <= 0 or box["height"] <= 0:
        return None
    return (box["x"] + box["width"] * 0.5, box["y"] + box["height"] * 0.5)


def _seek_css_animations(page: Page, elapsed_ms: float) -> None:
    page.evaluate(
        """(tMs) => {
            for (const anim of document.getAnimations()) {
                try {
                    if (anim.playState !== 'paused') anim.pause();
                    anim.currentTime = tMs;
                } catch {}
            }
        }""",
        elapsed_ms,
    )


def _eval_probe(page: Page) -> dict[str, Any]:
    return page.evaluate(f"() => (typeof window.__parityProbe === 'function' ? window.__parityProbe() : ({_FALLBACK_PROBE_JS})())")


def _perform_step(page: Page, step: dict[str, Any]) -> None:
    if "hover" in step:
        loc = _resolve_locator(page, step["hover"])
        if loc is None:
            raise LookupError(f"Web locator not found for hover: {step['hover']}")
        loc.hover()
    elif "click" in step:
        loc = _resolve_locator(page, step["click"])
        if loc is None:
            raise LookupError(f"Web locator not found for click: {step['click']}")
        loc.click()
    elif "press" in step:
        loc = _resolve_locator(page, step["press"])
        if loc is None:
            raise LookupError(f"Web locator not found for press: {step['press']}")
        center = _locator_center(loc)
        if not center:
            raise LookupError(f"No bounding box for press: {step['press']}")
        page.mouse.move(center[0], center[1])
        page.mouse.down()
        page.mouse.up()
    elif "drag" in step:
        d = step["drag"]
        loc = _resolve_locator(page, d["target"])
        if loc is None:
            raise LookupError(f"Web locator not found for drag: {d['target']}")
        center = _locator_center(loc)
        if not center:
            raise LookupError(f"No bounding box for drag: {d['target']}")
        x0, y0 = center
        dx, dy = float(d.get("dx", 0.0)), float(d.get("dy", 0.0))
        page.mouse.move(x0, y0)
        page.mouse.down()
        steps = max(4, int(d.get("steps", 10)))
        for s in range(1, steps + 1):
            frac = s / steps
            page.mouse.move(x0 + dx * frac, y0 + dy * frac)
        if d.get("cancel_escape"):
            page.keyboard.press("Escape")
        page.mouse.up()
    elif "wheel" in step:
        w = step["wheel"]
        loc = _resolve_locator(page, w["target"])
        if loc is None:
            raise LookupError(f"Web locator not found for wheel: {w['target']}")
        center = _locator_center(loc)
        if not center:
            raise LookupError(f"No bounding box for wheel: {w['target']}")
        page.mouse.move(center[0], center[1])
        page.mouse.wheel(float(w.get("dx", 0.0)), -float(w.get("dy", 0.0)))
    elif "type" in step:
        t = step["type"]
        loc = _resolve_locator(page, t["target"])
        if loc is None:
            raise LookupError(f"Web locator not found for type: {t['target']}")
        loc.click()
        page.keyboard.type(str(t["text"]))
    elif "key" in step:
        page.keyboard.press(str(step["key"]))


def _find_local_chromium() -> str | None:
    """Falls back to the highest-revision `chrome.exe` cached in `%LOCALAPPDATA%\\ms-playwright`."""
    local_app = os.environ.get("LOCALAPPDATA")
    if not local_app:
        return None
    root = Path(local_app) / "ms-playwright"
    if not root.exists():
        return None
    candidates: list[tuple[int, Path]] = []
    for entry in root.iterdir():
        if not entry.is_dir():
            continue
        m = re.match(r"chromium-(\d+)$", entry.name)
        if m:
            exe = entry / "chrome-win64" / "chrome.exe"
            if exe.exists():
                candidates.append((int(m.group(1)), exe))
    if candidates:
        candidates.sort(key=lambda item: item[0], reverse=True)
        return str(candidates[0][1])
    return None


class WebHarnessSession(AbstractContextManager["WebHarnessSession"]):
    """Manages a local Vite preview server + shared Chromium Playwright instance."""

    def __init__(self, web_dir: Path = WEB_DIR) -> None:
        self.web_dir = web_dir
        self._port = _find_free_port()
        self._proc: subprocess.Popen[bytes] | None = None
        self._pw: Playwright | None = None
        self._browser: Browser | None = None

    @property
    def base_url(self) -> str:
        return f"http://127.0.0.1:{self._port}"

    def __enter__(self) -> WebHarnessSession:
        from playwright.sync_api import Error as PlaywrightError, sync_playwright

        vite_name = "vite.cmd" if os.name == "nt" else "vite"
        vite_cmd = self.web_dir / "node_modules" / ".bin" / vite_name
        if not vite_cmd.exists():
            raise FileNotFoundError(f"Missing vite binary at {vite_cmd}; run npm install (or pnpm install) first")
        self._proc = subprocess.Popen(
            [str(vite_cmd), "preview", "--host", "127.0.0.1", "--port", str(self._port), "--strictPort"],
            cwd=str(self.web_dir),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
        )
        _wait_http_ok(self.base_url)
        self._pw = sync_playwright().start()
        try:
            self._browser = self._pw.chromium.launch(headless=True)
        except PlaywrightError:
            fallback_exe = _find_local_chromium()
            if not fallback_exe:
                raise
            self._browser = self._pw.chromium.launch(headless=True, executable_path=fallback_exe)
        return self

    def __exit__(self, exc_type: Any, exc: Any, tb: Any) -> None:
        if self._browser is not None:
            self._browser.close()
        if self._pw is not None:
            self._pw.stop()
        if self._proc is not None:
            self._proc.terminate()
            try:
                self._proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self._proc.kill()

    def run_scenario(
        self,
        official_demo: str,
        steps: list[dict[str, Any]],
        out_dir: Path,
        *,
        viewport: tuple[int, int] = DEFAULT_VIEWPORT,
        scale: int = DEFAULT_SCALE,
        iframe_height: int | None = None,
        dark: bool = False,
        compact: bool = False,
    ) -> dict[str, Any]:
        """Executes `steps` on one official Element Plus demo and saves screenshots + probe JSONs."""
        assert self._browser is not None
        out_dir.mkdir(parents=True, exist_ok=True)
        has_timed = any(isinstance(s.get("capture"), dict) and s["capture"].get("at_ms") for s in steps)

        ctx: BrowserContext = self._browser.new_context(
            viewport={"width": viewport[0], "height": viewport[1]},
            device_scale_factor=scale,
            locale="en-US",
        )
        page = ctx.new_page()
        errors: list[str] = []
        page.on("pageerror", lambda err: errors.append(f"pageerror: {err}"))
        page.on("console", lambda msg: errors.append(f"console.{msg.type}: {msg.text}") if msg.type == "error" else None)

        captures: dict[str, Any] = {}
        try:
            q = (
                f"demo={official_demo}"
                f"&dark={'1' if dark else '0'}"
                f"&theme={'dark' if dark else 'light'}"
                f"&compact={'1' if compact else '0'}"
            )
            if iframe_height:
                q += f"&iframe={iframe_height}"
            url = f"{self.base_url}/?{q}"

            if has_timed:
                page.clock.install(time=0)
            page.goto(url, wait_until="domcontentloaded")
            ready_expr = "Boolean(window.__PARITY_READY__ || window.__parityReady)"
            if has_timed:
                deadline = time.monotonic() + 15.0
                ready = False
                while time.monotonic() < deadline:
                    page.clock.run_for(16)
                    if page.evaluate(ready_expr):
                        ready = True
                        break
                    time.sleep(0.005)
                if not ready:
                    raise TimeoutError(f"Timed out waiting for parity ready flag on {official_demo}")
            else:
                page.wait_for_function(f"() => {ready_expr}", timeout=15_000)

            demo_err = page.evaluate("window.__PARITY_ERROR__ || window.__parityError || null")
            if demo_err:
                raise RuntimeError(f"Demo load error for {official_demo}: {demo_err}")

            for step in steps:
                if "capture" not in step:
                    _perform_step(page, step)
                    if not has_timed:
                        page.wait_for_timeout(120)
                    continue

                cap = step["capture"]
                if isinstance(cap, str):
                    name = cap
                    probe = _eval_probe(page)
                    shot_path = out_dir / f"{name}.png"
                    probe_path = out_dir / f"{name}.probe.json"
                    page.screenshot(path=str(shot_path))
                    probe_path.write_text(json.dumps(probe, indent=2, ensure_ascii=False), encoding="utf-8")
                    captures[name] = {"shot": str(shot_path), "probe": str(probe_path)}
                else:
                    name = str(cap["name"])
                    at_ms = sorted({int(x) for x in cap.get("at_ms", [0])})
                    frames: list[dict[str, Any]] = []
                    prev_t = 0
                    for t_ms in at_ms:
                        dt = max(0, t_ms - prev_t)
                        if dt > 0:
                            rem = dt
                            while rem > 0:
                                chunk = min(16, rem)
                                page.clock.run_for(chunk)
                                rem -= chunk
                        prev_t = t_ms
                        _seek_css_animations(page, float(t_ms))
                        probe = _eval_probe(page)
                        shot_path = out_dir / f"{name}@{t_ms}ms.png"
                        probe_path = out_dir / f"{name}@{t_ms}ms.probe.json"
                        page.screenshot(path=str(shot_path))
                        probe_path.write_text(json.dumps(probe, indent=2, ensure_ascii=False), encoding="utf-8")
                        frames.append({"t_ms": t_ms, "shot": str(shot_path), "probe": str(probe_path)})
                    captures[name] = {"frames": frames}
        finally:
            ctx.close()

        return {"demo": official_demo, "errors": errors, "captures": captures}
