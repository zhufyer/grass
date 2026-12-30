#!/usr/bin/env python3
"""Generates the Grass SVG icon system: logo, wordmark, product/platform icons, sprite."""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "grass-icons")
D = "#1B5E20"; M = "#2E7D32"; L = "#66BB6A"; LL = "#A5D6A7"; W = "#FFFFFF"

GRAD = f'''<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
<stop offset="0" stop-color="{L}"/><stop offset="1" stop-color="{M}"/></linearGradient></defs>'''

# Grass mark: three blades rising from a soil line, middle blade tallest
BLADES = (f'<path d="M20 50 C20 38 16 30 10 24 C20 27 26 36 27 50 Z" fill="{LL}"/>'
          f'<path d="M27 50 C27 32 30 18 37 8 C38 22 36 36 36 50 Z" fill="{W}"/>'
          f'<path d="M36 50 C38 38 44 30 54 26 C47 33 44 41 44 50 Z" fill="{LL}"/>'
          f'<rect x="12" y="49" width="40" height="4" rx="2" fill="{W}"/>')

def tile(glyph, extra=""):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">{GRAD}'
            f'<rect width="64" height="64" rx="14" fill="url(#g)"/>{extra}'
            f'<g fill="none" stroke="{W}" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round">{glyph}</g></svg>')

def leaf(x, y, s=1.0):
    """small grass sprout accent used on product icons"""
    return (f'<path transform="translate({x} {y}) scale({s})" d="M0 0 C0 -6 2 -10 6 -13 C6 -7 4 -3 3 0 Z" '
            f'fill="{LL}" stroke="none"/>')

ICONS = {
  # --- language & toolchain ---
  "grass-lang": ('<path d="M18 8 H38 L48 18 V56 H18 Z"/><path d="M38 8 V18 H48"/>'
                 f'<text x="33" y="45" font-family="Menlo,Consolas,monospace" font-size="13" font-weight="700" '
                 f'fill="{W}" stroke="none" text-anchor="middle">.gr</text>', leaf(24, 30, 0.9)),
  "compiler":   ('<path d="M10 22 L20 32 L10 42"/><path d="M28 42 H38"/>'
                 '<path d="M44 16 L54 16 L54 48 L44 48"/><path d="M44 32 H54"/>', ""),
  "runtime":    ('<circle cx="32" cy="32" r="18"/><path d="M28 24 L40 32 L28 40 Z"/>'
                 '<path d="M32 8 V12 M32 52 V56 M8 32 H12 M52 32 H56"/>', ""),
  "stdlib":     ('<path d="M12 14 H22 V50 H12 Z"/><path d="M26 14 H36 V50 H26 Z"/>'
                 '<path d="M40 16 L49 14 L55 48 L46 50 Z"/><path d="M12 22 H22 M26 22 H36"/>', ""),
  "package-manager": ('<path d="M32 8 L54 20 V44 L32 56 L10 44 V20 Z"/><path d="M10 20 L32 32 L54 20"/>'
                 '<path d="M32 32 V56"/><path d="M21 14 L43 26"/>', ""),
  "sdk":        ('<rect x="10" y="10" width="18" height="18" rx="4"/><rect x="36" y="10" width="18" height="18" rx="4"/>'
                 '<rect x="10" y="36" width="18" height="18" rx="4"/><path d="M45 38 V52 M38 45 H52"/>', ""),
  "cli":        ('<rect x="8" y="12" width="48" height="40" rx="6"/><path d="M16 26 L24 32 L16 38"/>'
                 '<path d="M30 40 H44"/>', ""),
  "debugger":   ('<ellipse cx="32" cy="36" rx="12" ry="15"/><path d="M32 21 V51"/>'
                 '<path d="M26 17 L22 11 M38 17 L42 11"/><path d="M20 30 H10 M44 30 H54 M20 42 H12 M44 42 H52"/>', ""),
  "lsp":        ('<path d="M10 14 H40 V36 H22 L14 44 V36 H10 Z"/>'
                 '<path d="M30 42 V48 H44 L52 54 V48 H54 V26 H46"/><path d="M18 22 H32 M18 28 H28"/>', ""),
  "memory":     ('<rect x="16" y="16" width="32" height="32" rx="4"/><rect x="25" y="25" width="14" height="14" rx="2"/>'
                 '<path d="M24 16 V9 M32 16 V9 M40 16 V9 M24 48 V55 M32 48 V55 M40 48 V55'
                 ' M16 24 H9 M16 32 H9 M16 40 H9 M48 24 H55 M48 32 H55 M48 40 H55"/>', ""),
  "networking": ('<circle cx="32" cy="14" r="6"/><circle cx="14" cy="48" r="6"/><circle cx="50" cy="48" r="6"/>'
                 '<path d="M29 19 L17 43 M35 19 L47 43 M20 48 H44"/>', ""),
  "testing":    ('<path d="M24 8 H40 M27 8 V24 L14 50 C12 54 14 56 18 56 H46 C50 56 52 54 50 50 L37 24 V8"/>'
                 '<path d="M24 40 L30 46 L41 34"/>', ""),
  # --- platforms (generic glyphs, not vendor logos) ---
  "windows":    ('<rect x="10" y="12" width="44" height="34" rx="4"/><path d="M10 22 H54"/>'
                 '<path d="M32 26 V42 M20 34 H44"/><path d="M24 54 H40 M32 46 V54"/>', ""),
  "macos":      ('<rect x="12" y="12" width="40" height="28" rx="4"/><path d="M6 48 H58 L54 54 H10 Z"/>'
                 f'<text x="32" y="32" font-family="Arial,Helvetica,sans-serif" font-size="15" fill="{W}" '
                 f'stroke="none" text-anchor="middle">⌘</text>', ""),
  "linux":      ('<rect x="8" y="12" width="48" height="40" rx="6"/><path d="M8 22 H56"/>'
                 '<circle cx="14" cy="17" r="0.8"/><circle cx="19" cy="17" r="0.8"/>'
                 '<path d="M16 32 L22 37 L16 42"/><path d="M27 43 H40"/>', ""),
  "android":    ('<rect x="14" y="6" width="36" height="52" rx="7"/><path d="M28 52 H36"/>'
                 '<path d="M22 34 C22 26 42 26 42 34 Z"/><path d="M24 25 L21 21 M40 25 L43 21"/>'
                 '<path d="M22 38 H42 V44 H22 Z"/>', ""),
  "web":        ('<circle cx="32" cy="32" r="22"/><path d="M10 32 H54"/>'
                 '<path d="M32 10 C24 18 24 46 32 54 C40 46 40 18 32 10"/>', ""),
  "cloud":      ('<path d="M18 44 H46 C52 44 56 40 56 34 C56 28 51 24 45 25 C43 18 37 14 30 15 '
                 'C23 16 19 22 19 28 C13 28 9 32 9 37 C9 41 13 44 18 44 Z"/><path d="M32 30 V52 M26 46 L32 52 L38 46"/>', ""),
  "wasm":       ('<rect x="10" y="10" width="44" height="44" rx="6"/>'
                 f'<text x="32" y="40" font-family="Menlo,Consolas,monospace" font-size="15" font-weight="700" '
                 f'fill="{W}" stroke="none" text-anchor="middle">WA</text>', ""),
  "ai":         ('<path d="M32 10 C20 10 14 18 14 26 C14 32 18 36 18 42 V50 H30"/>'
                 '<path d="M32 10 C44 10 50 18 50 26 C50 32 46 36 46 42 V50 H34"/><circle cx="25" cy="26" r="3"/>'
                 '<circle cx="39" cy="26" r="3"/><path d="M25 26 L32 34 L39 26 M32 34 V44"/>', ""),
  "grasshub":   ('<circle cx="18" cy="16" r="5"/><circle cx="18" cy="48" r="5"/><circle cx="46" cy="24" r="5"/>'
                 '<path d="M18 21 V43 M46 29 C46 40 26 36 20 44"/>', ""),
}

LABELS = {
  "grass-lang": "Grass source file", "compiler": "Compiler", "runtime": "Runtime", "stdlib": "Standard Library",
  "package-manager": "Package Manager", "sdk": "SDK", "cli": "CLI", "debugger": "Debugger", "lsp": "Language Server (LSP)",
  "memory": "Memory", "networking": "Networking", "testing": "Testing", "windows": "Windows", "macos": "macOS",
  "linux": "Linux", "android": "Android", "web": "Web", "cloud": "Cloud", "wasm": "WebAssembly", "ai": "AI",
  "grasshub": "GrassHub",
}

def logo():
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="256" height="256">{GRAD}'
            f'<rect width="64" height="64" rx="16" fill="url(#g)"/>{BLADES}</svg>')

def logo_mono(color):
    b = BLADES.replace(LL, color).replace(W, color)
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="256" height="256">{b}</svg>'

def wordmark(dark=False):
    txt = W if dark else D
    bg = f'<rect width="300" height="80" rx="16" fill="{D}"/>' if dark else ""
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 80" width="600" height="160">{GRAD}{bg}'
            f'<g transform="translate(8 8)"><rect width="64" height="64" rx="16" fill="url(#g)"/>{BLADES}</g>'
            f'<text x="88" y="56" font-family="Inter,Segoe UI,Helvetica,Arial,sans-serif" font-size="46" '
            f'font-weight="800" letter-spacing="-1" fill="{txt}">Grass</text></svg>')

def sprite():
    syms = []
    for name, (glyph, extra) in ICONS.items():
        inner = tile(glyph, extra).split(GRAD, 1)[1].rsplit("</svg>", 1)[0]
        inner = inner.replace('url(#g)', 'url(#grass-g)')
        syms.append(f'<symbol id="grass-{name}" viewBox="0 0 64 64"><title>{LABELS[name]}</title>{inner}</symbol>')
    lg = logo().split(GRAD, 1)[1].rsplit("</svg>", 1)[0].replace('url(#g)', 'url(#grass-g)')
    syms.insert(0, f'<symbol id="grass-logo" viewBox="0 0 64 64"><title>Grass</title>{lg}</symbol>')
    g = GRAD.replace('id="g"', 'id="grass-g"')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" style="display:none">{g}\n' + "\n".join(syms) + "\n</svg>\n")

def main():
    os.makedirs(f"{OUT}/logo", exist_ok=True)
    os.makedirs(f"{OUT}/icons", exist_ok=True)
    files = {
        "logo/grass-logo.svg": logo(),
        "logo/grass-logo-mono-green.svg": logo_mono(M),
        "logo/grass-logo-mono-white.svg": logo_mono(W),
        "logo/grass-wordmark.svg": wordmark(False),
        "logo/grass-wordmark-dark.svg": wordmark(True),
        "grass-sprite.svg": sprite(),
    }
    for n, (g, e) in ICONS.items():
        files[f"icons/{n}.svg"] = tile(g, e)
    for p, c in files.items():
        with open(f"{OUT}/{p}", "w") as f:
            f.write(c)
    # preview page
    cells = "".join(f'<div class="c"><svg width="64" height="64"><use href="#grass-{n}"/></svg><span>{LABELS[n]}</span></div>'
                    for n in ICONS)
    html = f'''<!doctype html><html><head><meta charset="utf-8"><title>Grass icons</title><style>
body{{font-family:Inter,Helvetica,Arial,sans-serif;background:#F4FAF4;color:{D};padding:24px}}
.g{{display:grid;grid-template-columns:repeat(auto-fill,120px);gap:16px}}
.c{{display:flex;flex-direction:column;align-items:center;gap:6px;font-size:12px;text-align:center}}
</style></head><body>{sprite()}<img src="logo/grass-wordmark.svg" width="300"><h3>Icons</h3><div class="g">{cells}</div>
<p>Usage: &lt;svg&gt;&lt;use href="grass-sprite.svg#grass-compiler"/&gt;&lt;/svg&gt;</p></body></html>'''
    with open(f"{OUT}/preview.html", "w") as f:
        f.write(html)
    print(len(files), "files")

if __name__ == "__main__":
    main()
