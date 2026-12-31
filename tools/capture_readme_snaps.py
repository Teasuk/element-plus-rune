#!/usr/bin/env python3
"""Capture DX12 showcase PNGs, all 82 Element Plus component/token PNGs, and social-preview.png."""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageStat

ROOT = Path(__file__).resolve().parent.parent
ROUTES_RS = ROOT / "examples/ep-gallery/src/routes.rs"
SHOWCASE_DIR = ROOT / "docs/assets/showcase"
COMPONENT_DIR = ROOT / "docs/assets/components"
SOCIAL_PREVIEW_PATH = ROOT / "docs/assets/social-preview.png"

EXPECTED_COUNTS = {
    "Basic": 12,
    "Configuration": 1,
    "Form": 25,
    "Data": 23,
    "Navigation": 9,
    "Feedback": 10,
    "Others": 2,
}

ROUTE_RE = re.compile(
    r'RouteMeta\s*\{\s*'
    r'slug:\s*"(?P<slug>[^"]+)",\s*'
    r'en:\s*"(?P<en>[^"]+)",\s*'
    r'zh:\s*"(?P<zh>[^"]+)",\s*'
    r'category:\s*Category::(?P<cat>[A-Za-z]+),',
    re.S,
)


def default_exe_path() -> Path:
    env_dir = os.environ.get("CARGO_TARGET_DIR")
    if env_dir:
        return Path(env_dir) / "test-quick" / "ep-gallery.exe"
    return ROOT / "target" / "test-quick" / "ep-gallery.exe"


def parse_routes() -> list[dict[str, str]]:
    text = ROUTES_RS.read_text(encoding="utf-8")
    items: list[dict[str, str]] = []
    counts: dict[str, int] = {}
    for m in ROUTE_RE.finditer(text):
        cat = m.group("cat")
        if cat == "Overview":
            continue
        items.append(
            {
                "slug": m.group("slug"),
                "en": m.group("en"),
                "zh": m.group("zh"),
                "category": cat,
            }
        )
        counts[cat] = counts.get(cat, 0) + 1
    if len(items) != 82 or counts != EXPECTED_COUNTS:
        raise RuntimeError(f"Unexpected route counts: total={len(items)}, counts={counts}")
    return items


def optimize_and_verify(path: Path) -> tuple[int, int, int]:
    if not path.exists() or path.stat().st_size < 4096:
        raise RuntimeError(f"Snapshot missing or too small: {path}")
    with Image.open(path) as img:
        rgb = img.convert("RGB")
        w, h = rgb.size
        stat = ImageStat.Stat(rgb)
        if sum(stat.stddev) < 1.0:
            raise RuntimeError(f"Blank image detected (stddev ~ 0): {path}")
        rgb.save(path, format="PNG", optimize=True)
    return path.stat().st_size, w, h


def run_snap(exe: Path, args: list[str], out_path: Path) -> tuple[str, int, int, int]:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    cmd = [str(exe), *args, "--snap", str(out_path)]
    proc = subprocess.run(
        cmd,
        cwd=str(ROOT),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=120,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"Command failed ({proc.returncode}): {' '.join(cmd)}\n{proc.stderr[-800:]}")
    size, w, h = optimize_and_verify(out_path)
    return out_path.name, size, w, h


def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        [
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\msyhbd.ttc",
            r"C:\Windows\Fonts\arialbd.ttf",
        ]
        if bold
        else [
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\msyh.ttc",
            r"C:\Windows\Fonts\arial.ttf",
        ]
    )
    for c in candidates:
        if Path(c).is_file():
            try:
                return ImageFont.truetype(c, size=size)
            except OSError:
                continue
    return ImageFont.load_default()


def rounded_card_with_shadow(base: Image.Image, src_path: Path, box: tuple[int, int, int, int], radius: int = 12, border_rgba=(255, 255, 255, 55)) -> None:
    if not src_path.is_file():
        return
    x, y, w, h = box
    with Image.open(src_path) as im:
        im = im.convert("RGB")
        # Crop slightly from top-left to fill aspect cleanly while keeping header sharp
        src_ratio = im.width / max(1, im.height)
        dst_ratio = w / max(1, h)
        if src_ratio > dst_ratio:
            new_w = int(im.height * dst_ratio)
            im = im.crop((0, 0, new_w, im.height))
        else:
            new_h = int(im.width / dst_ratio)
            im = im.crop((0, 0, im.width, new_h))
        im = im.resize((w, h), Image.Resampling.LANCZOS)

    mask = Image.new("L", (w, h), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, w - 1, h - 1), radius=radius, fill=255)

    shadow_pad = 32
    shadow = Image.new("RGBA", (w + shadow_pad * 2, h + shadow_pad * 2), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle(
        (shadow_pad, shadow_pad + 10, shadow_pad + w, shadow_pad + h + 10),
        radius=radius,
        fill=(0, 0, 0, 140),
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(16))
    base.alpha_composite(shadow, (x - shadow_pad, y - shadow_pad))

    card = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    card.paste(im, (0, 0), mask)
    ImageDraw.Draw(card).rounded_rectangle((0, 0, w - 1, h - 1), radius=radius, outline=border_rgba, width=2)
    base.alpha_composite(card, (x, y))


def make_social_preview() -> None:
    W, H = 1280, 640
    bg = Image.new("RGBA", (W, H), (10, 14, 24, 255))
    draw = ImageDraw.Draw(bg)

    # Smooth diagonal dark-navy -> Element Plus blue-accent gradient
    for y in range(H):
        t = y / (H - 1)
        r = int(10 + 12 * t)
        g = int(16 + 22 * t)
        b = int(32 + 34 * t)
        draw.line([(0, y), (W, y)], fill=(r, g, b, 255))

    # Subtle radial glows
    glow1 = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd1 = ImageDraw.Draw(glow1)
    gd1.ellipse((-120, -140, 560, 500), fill=(64, 158, 255, 62))
    gd1.ellipse((780, 260, 1420, 820), fill=(64, 158, 255, 52))
    gd1.ellipse((460, -180, 1020, 320), fill=(103, 194, 58, 26))
    glow1 = glow1.filter(ImageFilter.GaussianBlur(80))
    bg = Image.alpha_composite(bg, glow1)

    # Layered real DX12 screenshots on the right
    rounded_card_with_shadow(bg, SHOWCASE_DIR / "overview-light.png", (620, 58, 600, 375), radius=12, border_rgba=(255, 255, 255, 95))
    rounded_card_with_shadow(bg, SHOWCASE_DIR / "overview-dark.png", (575, 232, 540, 338), radius=12, border_rgba=(64, 158, 255, 130))
    rounded_card_with_shadow(bg, SHOWCASE_DIR / "color-picker-dark.png", (870, 336, 365, 255), radius=10, border_rgba=(103, 194, 58, 120))

    # Left hero branding & pills
    draw = ImageDraw.Draw(bg)
    # Logo badge (Element Plus #409EFF rounded square)
    draw.rounded_rectangle((62, 108, 118, 164), radius=14, fill=(64, 158, 255, 255))
    f_logo = load_font(30, bold=True)
    draw.text((79, 114), "E", font=f_logo, fill=(255, 255, 255, 255))

    f_badge = load_font(16, bold=True)
    draw.rounded_rectangle((132, 120, 278, 152), radius=16, fill=(64, 158, 255, 38), outline=(64, 158, 255, 120), width=1)
    draw.text((148, 125), "v0.1.1 · Safe Rust", font=f_badge, fill=(140, 200, 255, 255))

    f_title = load_font(54, bold=True)
    draw.text((60, 186), "Element Plus", font=f_title, fill=(245, 248, 255, 255))
    draw.text((60, 246), "Rune", font=f_title, fill=(64, 158, 255, 255))

    f_sub = load_font(21, bold=False)
    draw.text((62, 326), "Native GPU-rendered Element Plus 2.14.10", font=f_sub, fill=(208, 218, 235, 255))
    draw.text((62, 356), "Zero DOM · Zero Electron · Strict 0 FPS Idle", font=f_sub, fill=(150, 166, 192, 255))

    pills = [
        ("83 Routes · 605/605 Demos", (64, 158, 255)),
        ("293 Official Icons", (103, 194, 58)),
        ("DX12 · Metal · Vulkan · WebGPU", (230, 162, 60)),
        ("100% Safe Rust (#![forbid(unsafe_code)])", (160, 190, 255)),
    ]
    px, py = 62, 424
    f_pill = load_font(15, bold=True)
    for label, rgb in pills:
        bbox = draw.textbbox((0, 0), label, font=f_pill)
        tw = bbox[2] - bbox[0]
        pw = tw + 30
        if px + pw > 555:
            px = 62
            py += 44
        draw.rounded_rectangle(
            (px, py, px + pw, py + 34),
            radius=17,
            fill=(rgb[0], rgb[1], rgb[2], 32),
            outline=(rgb[0], rgb[1], rgb[2], 125),
            width=1,
        )
        draw.text((px + 15, py + 7), label, font=f_pill, fill=(235, 242, 255, 255))
        px += pw + 10

    f_foot = load_font(15, bold=False)
    draw.text((62, 560), "github.com/Teasuk/element-plus-rune  ·  MIT License", font=f_foot, fill=(128, 144, 170, 255))

    SOCIAL_PREVIEW_PATH.parent.mkdir(parents=True, exist_ok=True)
    out_rgb = bg.convert("RGB")
    out_rgb.save(SOCIAL_PREVIEW_PATH, format="PNG", optimize=True)
    print(f"[snap] wrote {SOCIAL_PREVIEW_PATH} ({SOCIAL_PREVIEW_PATH.stat().st_size:,} bytes, {W}x{H})", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="Capture DX12 showcase & component snapshots for README.")
    parser.add_argument("--exe", type=Path, default=default_exe_path(), help="Path to ep-gallery.exe")
    parser.add_argument("--jobs", type=int, default=4, help="Parallel capture workers")
    parser.add_argument("--only-showcase", action="store_true")
    parser.add_argument("--only-components", action="store_true")
    parser.add_argument("--only-social", action="store_true")
    parser.add_argument("--skip-existing", action="store_true")
    parser.add_argument("--no-social", action="store_true")
    args = parser.parse_args()

    if args.only_social:
        make_social_preview()
        return 0

    if not args.exe.is_file():
        print(f"Missing {args.exe}. Build with: cargo build --profile test-quick -p ep-gallery --features dev-knobs", file=sys.stderr)
        return 2

    t0 = time.perf_counter()
    jobs: list[tuple[list[str], Path]] = []
    want_all = not (args.only_showcase or args.only_components)

    if want_all or args.only_showcase:
        showcase_specs = [
            ("overview-light.png", ["--component", "overview", "--en", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("overview-dark.png", ["--component", "overview", "--dark", "--en", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("overview-zh.png", ["--component", "overview", "--zh", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("overview-mobile.png", ["--component", "overview", "--en", "--size", "480x820", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("color-tokens.png", ["--component", "color", "--en", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("form-dark.png", ["--component", "form", "--dark", "--en", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("table-v2-light.png", ["--component", "table-v2", "--en", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
            ("color-picker-dark.png", ["--component", "color-picker-panel", "--dark", "--en", "--size", "1440x900", "--scale", "1.25", "--settle", "--at", "0.25"]),
        ]
        for name, cli in showcase_specs:
            out = SHOWCASE_DIR / name
            if args.skip_existing and out.is_file():
                continue
            jobs.append((cli, out))

    if want_all or args.only_components:
        for item in parse_routes():
            out = COMPONENT_DIR / f"{item['slug']}.png"
            if args.skip_existing and out.is_file():
                continue
            jobs.append(
                (
                    ["--component", item["slug"], "--en", "--size", "1200x760", "--scale", "1.0", "--settle", "--at", "0.25"],
                    out,
                )
            )

    print(f"[snap] running {len(jobs)} capture job(s) with {args.jobs} worker(s) using {args.exe}", flush=True)
    failures: list[str] = []
    done = 0
    total_bytes = 0
    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        futs = {pool.submit(run_snap, args.exe, cli, out): out for cli, out in jobs}
        for fut in as_completed(futs):
            out = futs[fut]
            try:
                name, sz, w, h = fut.result()
                done += 1
                total_bytes += sz
                if done % 10 == 0 or done == len(jobs) or out.parent == SHOWCASE_DIR:
                    print(f"[snap] [{done}/{len(jobs)}] {name} ({sz/1024:.1f} KiB, {w}x{h})", flush=True)
            except Exception as exc:
                failures.append(f"{out.name}: {exc}")
                print(f"[snap] FAILED {out.name}: {exc}", file=sys.stderr, flush=True)

    if failures:
        print(f"[snap] {len(failures)} failure(s) occurred.", file=sys.stderr)
        return 1

    if not args.no_social and (want_all or args.only_showcase):
        make_social_preview()

    elapsed = time.perf_counter() - t0
    print(f"[snap] completed {done} capture(s) in {elapsed:.1f}s (batch PNGs = {total_bytes/1024/1024:.2f} MiB)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
