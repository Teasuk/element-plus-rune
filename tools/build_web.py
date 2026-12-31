#!/usr/bin/env python3
"""WASM/WebGPU builder, asset stager, and static server for ep-gallery."""

from __future__ import annotations

import argparse
import functools
import gzip
import hashlib
import http.server
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tomllib

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKSPACE_LIB_CRATES = (
    "ep-tokens",
    "ep-primitives",
    "ep-widgets",
    "element-plus-rune",
)
INTER_FACES = ("Inter-Regular.ttf", "Inter-Medium.ttf", "Inter-SemiBold.ttf")


def run(cmd: list[str], *, env: dict[str, str] | None = None, capture: bool = False) -> subprocess.CompletedProcess[str]:
    print(f"[web] $ {' '.join(cmd)}", flush=True)
    return subprocess.run(
        cmd,
        cwd=REPO_ROOT,
        env=env,
        text=True,
        encoding="utf-8",
        errors="replace",
        capture_output=capture,
        check=True,
    )


def find_cargo() -> str:
    found = shutil.which("cargo")
    if not found:
        sys.exit("error: `cargo` not found on PATH")
    return found


def expected_wasm_bindgen_version() -> str:
    lock_path = REPO_ROOT / "Cargo.lock"
    with lock_path.open("rb") as fh:
        lock = tomllib.load(fh)
    for pkg in lock.get("package", []):
        if pkg.get("name") == "wasm-bindgen":
            return str(pkg["version"])
    sys.exit("error: `wasm-bindgen` not found in Cargo.lock")


def verify_wasm_bindgen_cli() -> str:
    expected = expected_wasm_bindgen_version()
    exe = shutil.which("wasm-bindgen")
    if not exe:
        sys.exit(
            f"error: `wasm-bindgen` not found on PATH. Install it with:\n"
            f"  cargo install wasm-bindgen-cli --version {expected} --locked"
        )
    proc = subprocess.run([exe, "--version"], text=True, capture_output=True, check=True)
    actual = proc.stdout.strip()
    if actual != f"wasm-bindgen {expected}":
        sys.exit(
            f"error: wasm-bindgen version mismatch (found {actual!r}, expected 'wasm-bindgen {expected}').\n"
            f"Install matching CLI:\n"
            f"  cargo install wasm-bindgen-cli --version {expected} --locked"
        )
    return exe


def get_target_dir(cargo: str) -> pathlib.Path:
    proc = run([cargo, "metadata", "--no-deps", "--format-version", "1"], capture=True)
    meta = json.loads(proc.stdout)
    return pathlib.Path(meta["target_directory"])


def get_wasm_metadata(cargo: str) -> dict:
    manifest = str(REPO_ROOT / "examples" / "ep-gallery" / "Cargo.toml")
    base = [
        cargo,
        "metadata",
        "--format-version",
        "1",
        "--filter-platform",
        "wasm32-unknown-unknown",
        "--manifest-path",
        manifest,
    ]
    try:
        proc = run([*base, "--offline"], capture=True)
    except subprocess.CalledProcessError:
        proc = run(base, capture=True)
    return json.loads(proc.stdout)


def resolved_dependency_packages(meta: dict, root_name: str = "ep-gallery") -> list[tuple[dict, dict]]:
    pkgs = {p["id"]: p for p in meta["packages"]}
    members = set(meta.get("workspace_members", []))
    root_id = next(
        (p["id"] for p in meta["packages"] if p["id"] in members and p["name"] == root_name),
        None,
    )
    if root_id is None:
        root_id = next((p["id"] for p in meta["packages"] if p["name"] == root_name), None)
    if root_id is None:
        sys.exit(f"error: package {root_name!r} missing from cargo metadata")

    nodes = {n["id"]: n for n in (meta.get("resolve") or {}).get("nodes", [])}
    if root_id not in nodes:
        sys.exit(f"error: package {root_name!r} missing from resolve graph")

    seen = {root_id}
    todo = [root_id]
    out: list[tuple[dict, dict]] = []
    while todo:
        cur = todo.pop()
        node = nodes.get(cur)
        if node is None:
            continue
        out.append((pkgs[cur], node))
        for dep in node.get("deps", []):
            kinds = dep.get("dep_kinds") or [{"kind": None}]
            if not any(dk.get("kind") is None for dk in kinds):
                continue
            pid = dep["pkg"]
            if pid not in seen and pid in pkgs:
                seen.add(pid)
                todo.append(pid)
    return out


def pkg_dir(pkg: dict) -> pathlib.Path:
    return pathlib.Path(pkg["manifest_path"]).resolve().parent


def copy_inter_faces(deps: list[tuple[dict, dict]], out_dir: pathlib.Path) -> None:
    candidates: list[pathlib.Path] = []
    fallback: list[pathlib.Path] = []
    for pkg, node in deps:
        name = pkg["name"]
        feats = set(node.get("features", []))
        web_dir = pkg_dir(pkg) / "assets" / "web"
        if web_dir.is_dir() and all((web_dir / f).is_file() for f in INTER_FACES):
            if name in ("rune-text-fonts", "rune-ui-text-fonts"):
                candidates.append(web_dir)
            elif name in ("rune", "rune-ui") or ({"embedded-fonts", "embedded-sans"} & feats):
                fallback.append(web_dir)
    chosen = candidates[0] if candidates else (fallback[0] if fallback else None)
    if chosen is None:
        print("[web] note: no embedded Inter font directory found; skipping font copy", flush=True)
        return
    for face in INTER_FACES:
        src = chosen / face
        shutil.copy2(src, out_dir / face)
    print(f"[web] copied Inter fonts from {chosen}", flush=True)


def optimize_wasm_file(path: pathlib.Path) -> None:
    wasm_opt = shutil.which("wasm-opt")
    if not wasm_opt:
        print(f"[web] note: `wasm-opt` not found on PATH; skipping optimization for {path.name}", flush=True)
        return
    tmp = path.with_suffix(".opt.wasm")
    orig_size = path.stat().st_size
    cmd = [
        wasm_opt,
        "-Oz",
        "--enable-bulk-memory",
        "--enable-nontrapping-float-to-int",
        "--enable-sign-ext",
        "--enable-reference-types",
        str(path),
        "-o",
        str(tmp),
    ]
    try:
        run(cmd)
    except subprocess.CalledProcessError as exc:
        print(f"[web] warning: wasm-opt failed on {path.name} ({exc}); keeping original", flush=True)
        tmp.unlink(missing_ok=True)
        return
    if tmp.is_file():
        opt_size = tmp.stat().st_size
        if opt_size < orig_size:
            tmp.replace(path)
            saved = orig_size - opt_size
            print(
                f"[web] wasm-opt -Oz {path.name}: {orig_size:,} -> {opt_size:,} bytes (saved {saved:,} bytes)",
                flush=True,
            )
        else:
            tmp.unlink(missing_ok=True)
            print(f"[web] wasm-opt -Oz {path.name}: kept original ({orig_size:,} bytes <= {opt_size:,})", flush=True)


def sha256_16(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()[:16]


def write_index_html(out_dir: pathlib.Path) -> None:
    js_hash = sha256_16(out_dir / "app.js")
    wasm_path = out_dir / "app_bg.wasm"
    wasm_hash = sha256_16(wasm_path)
    wasm_size = wasm_path.stat().st_size
    favicon = (
        "data:image/svg+xml,"
        "%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E"
        "%3Crect width='32' height='32' rx='8' fill='%23409EFF'/%3E"
        "%3Cpath fill='%23fff' d='M9 10h14v3H12.5v2.5H21v3h-8.5V21H23v3H9z'/%3E"
        "%3C/svg%3E"
    )
    html = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="color-scheme" content="light dark">
<meta name="description" content="Native GPU-rendered Element Plus 2.14.10 component library in 100% Safe Rust — 83 routes, 605 official demos, 293 icons, live via WebGPU / WASM.">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Element Plus Rune">
<meta property="og:title" content="Element Plus Rune — GPU-Rendered Element Plus in 100% Safe Rust">
<meta property="og:description" content="Zero Electron, zero DOM, zero WebView, strict 0-FPS idle. Try all 83 routes and 605 official Element Plus 2.14.10 demos live via WebGPU / WASM.">
<meta property="og:url" content="https://teasuk.github.io/element-plus-rune/">
<meta property="og:image" content="https://teasuk.github.io/element-plus-rune/social-preview.png">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="Element Plus Rune — Native GPU UI Library in 100% Safe Rust">
<meta name="twitter:description" content="83 routes, 605/605 official Element Plus 2.14.10 demos, 293 icons, strict 0-FPS idle — live in WebGPU / WASM.">
<meta name="twitter:image" content="https://teasuk.github.io/element-plus-rune/social-preview.png">
<link rel="icon" type="image/svg+xml" href="{favicon}">
<title>Element Plus Rune — Live WebGPU / WASM Demo</title>
<style>
html,body{{margin:0;width:100%;height:100%;overflow:hidden;overscroll-behavior:none;touch-action:pinch-zoom;background:#ffffff;color:#303133}}
#status{{position:fixed;inset:0;display:flex;align-items:center;justify-content:center;padding:24px;font:14px/1.5 system-ui,-apple-system,"Segoe UI","Microsoft YaHei",sans-serif;background:#f2f3f5;color:#303133;z-index:10}}
.card{{width:min(420px,100%);padding:24px 28px;border-radius:8px;background:#ffffff;box-shadow:0 12px 32px rgba(0,0,0,0.06),0 2px 6px rgba(0,0,0,0.04);border:1px solid #e4e7ed}}
.title{{font-size:18px;font-weight:600;margin-bottom:4px;color:#303133}}
.sub{{font-size:12px;color:#909399;margin-bottom:16px}}
.track{{width:100%;height:6px;border-radius:999px;background:#ebeef5;overflow:hidden}}
#bar{{height:100%;width:0%;border-radius:999px;background:#409EFF;transition:width .12s ease-out}}
#label{{margin-top:10px;font-size:12px;color:#606266;font-variant-numeric:tabular-nums;word-break:break-word}}
.meta{{margin-top:14px;display:flex;justify-content:space-between;align-items:center;font-size:11px;color:#909399}}
.meta a{{color:#409EFF;text-decoration:none}}
.meta a:hover{{text-decoration:underline}}
.err #bar{{background:#F56C6C;width:100%}}
.err #label{{color:#F56C6C}}
@media (prefers-color-scheme: dark){{
  html,body{{background:#141414;color:#E5EAF3}}
  #status{{background:#0A0A0A;color:#E5EAF3}}
  .card{{background:#1D1E1F;border-color:#414243;box-shadow:0 12px 32px rgba(0,0,0,0.45)}}
  .title{{color:#E5EAF3}}
  .sub,.meta{{color:#8D9095}}
  .track{{background:#363637}}
  #label{{color:#CFD3DC}}
}}
:focus-visible{{outline:2px solid #409EFF;outline-offset:2px}}
</style>
</head>
<body>
<main id="status" aria-live="polite">
  <div class="card">
    <div class="title">Element Plus Rune</div>
    <div class="sub" id="sub">83 routes · 605 official demos · 100% Safe Rust GPU UI · WebGPU / WASM</div>
    <div class="track"><div id="bar"></div></div>
    <div id="label">Loading WASM module…</div>
    <div class="meta">
      <span id="hint">Zero DOM · WebGPU + auto CPU fallback</span>
      <a href="https://github.com/Teasuk/element-plus-rune" target="_blank" rel="noopener">GitHub ↗</a>
    </div>
  </div>
</main>
<script type="module">
import init from './app.js?v={js_hash}';
const WASM_BYTES = {wasm_size};
const statusEl = document.querySelector('#status');
const subEl = document.querySelector('#sub');
const hintEl = document.querySelector('#hint');
const barEl = document.querySelector('#bar');
const labelEl = document.querySelector('#label');
const qLocale = new URLSearchParams(window.location.search).get('locale') || '';
const navLang = (qLocale || navigator.language || '').toLowerCase();
const isZh = navLang.startsWith('zh');
document.documentElement.lang = isZh ? 'zh-CN' : 'en';
if (isZh) {{
    if (subEl) subEl.textContent = '83 路由 · 605 官方示例 · 纯 Safe Rust 原生 GPU 组件库 · WebGPU / WASM';
    if (hintEl) hintEl.textContent = '零 DOM · WebGPU 渲染 + 自动 CPU 回退';
    if (labelEl) labelEl.textContent = '正在加载 WASM 模块…';
}}
const fmtMb = (n) => (n / (1024 * 1024)).toFixed(1);
try {{
    const resp = await fetch('./app_bg.wasm?v={wasm_hash}');
    if (!resp.ok) {{
        throw new Error(`HTTP ${{resp.status}} ${{resp.statusText}} while fetching app_bg.wasm`);
    }}
    let moduleSource = resp;
    if (resp.body) {{
        const reader = resp.body.getReader();
        let loaded = 0;
        const stream = new ReadableStream({{
            async pull(controller) {{
                const {{ done, value }} = await reader.read();
                if (done) {{
                    if (barEl) barEl.style.width = '100%';
                    if (labelEl) labelEl.textContent = isZh ? '正在初始化 WebGPU 运行时…' : 'Initializing WebGPU runtime…';
                    controller.close();
                    return;
                }}
                loaded += value.byteLength;
                const pct = WASM_BYTES > 0 ? Math.min(100, (loaded / WASM_BYTES) * 100) : 0;
                if (barEl) barEl.style.width = `${{pct.toFixed(1)}}%`;
                if (labelEl) {{
                    labelEl.textContent = isZh
                        ? `正在下载 WASM: ${{fmtMb(loaded)}} / ${{fmtMb(WASM_BYTES)}} MB (${{Math.round(pct)}}%)`
                        : `Loading WASM: ${{fmtMb(loaded)}} / ${{fmtMb(WASM_BYTES)}} MB (${{Math.round(pct)}}%)`;
                }}
                controller.enqueue(value);
            }},
            cancel(reason) {{
                return reader.cancel(reason);
            }},
        }});
        moduleSource = new Response(stream, {{
            status: 200,
            headers: {{ 'Content-Type': 'application/wasm' }},
        }});
    }}
    await init({{ module_or_path: moduleSource }});
    statusEl?.remove();
}} catch (error) {{
    statusEl?.classList.add('err');
    if (labelEl) labelEl.textContent = String(error);
    console.error(error);
}}
</script>
</body>
</html>
"""
    (out_dir / "index.html").write_text(html, encoding="utf-8", newline="\n")
    print(f"[web] wrote {out_dir / 'index.html'} (js={js_hash}, wasm={wasm_hash}, raw={wasm_size:,} B)", flush=True)


def build_web(out_dir: pathlib.Path, *, release: bool, opt: bool, locked: bool = False) -> None:
    cargo = find_cargo()
    wasm_bindgen = verify_wasm_bindgen_cli()
    target_dir = get_target_dir(cargo)
    out_dir.mkdir(parents=True, exist_ok=True)

    env = os.environ.copy()
    if release:
        profile = "release"
        env.update(
            {
                "CARGO_PROFILE_RELEASE_OPT_LEVEL": env.get("CARGO_PROFILE_RELEASE_OPT_LEVEL", "s"),
                "CARGO_PROFILE_RELEASE_LTO": env.get("CARGO_PROFILE_RELEASE_LTO", "thin"),
                "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": env.get("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "16"),
                "CARGO_PROFILE_RELEASE_DEBUG": env.get("CARGO_PROFILE_RELEASE_DEBUG", "0"),
                "CARGO_PROFILE_RELEASE_STRIP": env.get("CARGO_PROFILE_RELEASE_STRIP", "debuginfo"),
            }
        )
        cargo_cmd = [
            cargo,
            "build",
            "-p",
            "ep-gallery",
            "--lib",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ]
    else:
        profile = "web-dev"
        cargo_cmd = [
            cargo,
            "build",
            "-p",
            "ep-gallery",
            "--lib",
            "--target",
            "wasm32-unknown-unknown",
            "--profile",
            "web-dev",
            "--config",
            'profile.web-dev.inherits="dev"',
            "--config",
            "profile.web-dev.debug=0",
            "--config",
            'profile.web-dev.package."*".opt-level=1',
        ]
        for crate in WORKSPACE_LIB_CRATES:
            cargo_cmd.extend(["--config", f'profile.web-dev.package."{crate}".opt-level=1'])

    if locked:
        cargo_cmd.append("--locked")

    run(cargo_cmd, env=env)

    artifact = target_dir / "wasm32-unknown-unknown" / profile / "ep_gallery.wasm"
    if not artifact.is_file():
        sys.exit(f"error: expected WASM artifact at {artifact}")

    snippets_dir = out_dir / "snippets"
    if snippets_dir.is_dir():
        shutil.rmtree(snippets_dir)

    wb_cmd = [
        wasm_bindgen,
        "--target",
        "web",
        "--out-dir",
        str(out_dir),
        "--out-name",
        "app",
    ]
    if release:
        wb_cmd.append("--remove-name-section")
    wb_cmd.append(str(artifact))
    run(wb_cmd)

    meta = get_wasm_metadata(cargo)
    deps = resolved_dependency_packages(meta, "ep-gallery")
    copy_inter_faces(deps, out_dir)

    if opt:
        optimize_wasm_file(out_dir / "app_bg.wasm")

    social_preview = REPO_ROOT / "docs" / "assets" / "social-preview.png"
    if social_preview.is_file():
        shutil.copy2(social_preview, out_dir / "social-preview.png")
        print(f"[web] copied social-preview.png -> {out_dir / 'social-preview.png'}", flush=True)

    (out_dir / ".nojekyll").write_text("", encoding="utf-8")
    write_index_html(out_dir)

    wasm_bytes = (out_dir / "app_bg.wasm").read_bytes()
    gz_size = len(gzip.compress(wasm_bytes, mtime=0))
    print(
        f"[web] build complete ({profile}): {out_dir} "
        f"(app_bg.wasm = {len(wasm_bytes):,} bytes raw, {gz_size:,} bytes gzip)",
        flush=True,
    )


class WebHandler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript; charset=utf-8",
        ".mjs": "text/javascript; charset=utf-8",
        ".ttf": "font/ttf",
        ".json": "application/json; charset=utf-8",
        ".html": "text/html; charset=utf-8",
        ".svg": "image/svg+xml",
    }

    def end_headers(self) -> None:
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()


def serve_web(out_dir: pathlib.Path, *, bind: str, port: int) -> None:
    if not out_dir.is_dir():
        sys.exit(f"error: output directory does not exist: {out_dir}")
    handler = functools.partial(WebHandler, directory=str(out_dir))
    server = http.server.ThreadingHTTPServer((bind, port), handler)
    url = f"http://{bind}:{port}/"
    print(f"[web] serving {out_dir} at {url}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\n[web] server stopped", flush=True)
    finally:
        server.server_close()


def main() -> None:
    parser = argparse.ArgumentParser(description="Build and serve ep-gallery for Web (WASM/WebGPU)")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dev", action="store_true", help="Fast web-dev build (default)")
    mode.add_argument("--release", action="store_true", help="Optimized release build")
    parser.add_argument("--out", default="target/web", help="Output directory (default: target/web)")
    parser.add_argument("--opt", action="store_true", help="Run wasm-opt -Oz when available on PATH")
    parser.add_argument("--locked", action="store_true", help="Pass --locked to cargo build")
    parser.add_argument("--serve", action="store_true", help="Start HTTP server after building")
    parser.add_argument("--serve-only", action="store_true", help="Skip building and serve existing output")
    parser.add_argument("--port", type=int, default=8080, help="HTTP server port (default: 8080)")
    parser.add_argument("--bind", default="127.0.0.1", help="HTTP bind address (default: 127.0.0.1)")
    args = parser.parse_args()

    out_dir = pathlib.Path(args.out)
    if not out_dir.is_absolute():
        out_dir = REPO_ROOT / out_dir

    if not args.serve_only:
        build_web(
            out_dir,
            release=args.release,
            opt=args.opt,
            locked=args.locked,
        )

    if args.serve or args.serve_only:
        serve_web(out_dir, bind=args.bind, port=args.port)


if __name__ == "__main__":
    main()
