# Grass Icon System v1

- logo/: grass-logo (app icon), mono green/white, wordmark (light/dark)
- icons/: 21 icons, 64x64 viewBox, green gradient tile, white 3.2px rounded strokes
  grass-lang, compiler, runtime, stdlib, package-manager, sdk, cli, debugger, lsp,
  memory, networking, testing, windows, macos, linux, android, web, cloud, wasm, ai, grasshub
- grass-sprite.svg: all icons as <symbol id="grass-NAME">; use: <svg><use href="grass-sprite.svg#grass-compiler"/></svg>
- preview.html / grass-icons-preview.png: overview
- Colors: #1B5E20 #2E7D32 #66BB6A #A5D6A7 #FFFFFF
- Platform icons are generic glyphs, not vendor logos (avoids trademark issues).
- Regenerate: python3 ../make_icons.py
