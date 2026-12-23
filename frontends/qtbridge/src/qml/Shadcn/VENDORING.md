# Vendored Shadcn QML module

Upstream: https://github.com/JunchongTang/shadcn-qtquick
Pinned commit: e21710b45f68eecc6ccc293da21aaad42f1952ca
License: MIT (see LICENSE in this directory).

All `src/qml/**/*.qml` files from upstream are copied here
flattened (upstream CMake registers them as a flat `Shadcn`
module; `qmldir` in this directory reproduces that registry —
`Theme` as singleton, every other file by type name).
`build.rs` packs `src/qml/**` recursively, so the module ships
inside the rcc bundle at `qrc:/qt/qml/bakajiten/qml/Shadcn/`
and resolves through the `qrc:/qt/qml` import path already
registered at startup. No C++/CMake needed: the upstream module
is pure QML (its only C++-adjacent pieces are the optional
pyramid-blur shaders for `BlurChain.qml`, not vendored here —
that component is unused).

## Lucide icons (vendored subset)

Upstream LucideIcons module:
https://github.com/JunchongTang/lucide-icons-qtquick pinned at
842328143e8bc548b918230e11ef332558f59001 (MIT, see
LICENSE-lucide-qtquick; the Lucide font itself is ISC licensed
by the Lucide team). Only `assets/lucide.ttf` and
`assets/lucide_codepoints.js` are vendored (under `assets/`);
the upstream module's native `IconFont` C++ type is replaced
by the pure-QML `LucideGlyph.qml` (FontLoader + Text glyph),
which `SvgIcon` uses for bare icon names. `build.rs` packs
`.ttf`/`.js` assets alongside `.qml` files.

## Local patches vs upstream

- `qmldir` (generated): `prefer` points at the bundle prefix
  (`:/qt/qml/bakajiten/qml/Shadcn/`), and `build.rs` packs
  `qmldir` files alongside `.qml` files.

- `Theme.qml`: added writable `uiScale` (bakajiten interface
  scale, 25% steps); `textXs`..`text4xl` sizes and all `space*`
  tokens are multiplied by it (so component paddings/heights
  follow the scale). Added a `link` color token (upstream has
  none).
- `Icon.qml`: dropped the `LucideIcons` import; the default
  delegate is `SvgIcon` instead of `LucideIcon`.
- `SvgIcon.qml` (new): renders custom SVG artwork by URL with
  the delegate contract (`name`/`size`/`color`). bakajiten
  icons are pre-tinted data URLs from the Rust shaper, passed
  through shadcn `Button.iconName`. Bare glyph names passed by
  vendored components (`check`, `x`, `chevron-down`, ...) fall
  back to a text glyph in the delegate color.
- `Dialog.qml`: rewritten on `Window` (was a Controls
  Popup/Dialog). Popup has no minimum-size API, so Popup.Window
  dialogs could be collapsed below their content by a manual
  resize; Window gives WM-enforced `minimumWidth`/`minimumHeight`
  and modality via `Qt.WindowModal` + `transientParent` (the
  enclosing ApplicationWindow by default). The Popup-era API is
  kept (`modal` maps to WindowModal; `popupType`/`closePolicy`
  accepted and ignored; `open()` shows), there is no modal
  scrim, and the dialog never sets its own position (callers
  must not use `anchors.centerIn`; the compositor places
  transients — Wayland ignores client x/y). Added a
  `surfaceColor` override
  (default popover; the kanji dialog paints the background).
  Added a per-dialog `cornerRadius` override
  (-1 = `Theme.radiusXl`); bakajiten dialogs set it to 0 for
  square corners. Enter/exit zoom transitions removed
  (dialogs appear/disappear instantly); the surface
  MultiEffect shadow is disabled and the layer is off
  entirely (its padding strip was transparent at the window
  bottom and left an inner hairline; toplevel windows get
  the compositor shadow). The surface also bleeds its color
  64px past its bounds (child rect) to fill QPA
  window-decoration margins, which otherwise show as a
  transparent frame between chrome and surface on Wayland. Added `showHeader`
  (default true); bakajiten
  window dialogs set it false — the window manager title bar
  already shows title + close button for top-level windows.
- `Button.qml`: `iconGlyphSize` override (-1 = size-variant
  glyph). Checked toggle state (Ghost/Secondary/Outline)
  fills with `primary`/`primaryForeground` (upstream never
  styles `checked`); Ghost and Secondary hover use
  `foreground` alpha 0.16 (ghost wash) instead of `muted` /
  darker-secondary, so hover reads on any surface.
- `NativeSelect.qml`: option hover uses a foreground alpha
  wash, selected row uses orange `primary` (upstream `accent`
  collides with the brightened popover, same as menu items);
  selected row also gets Select's trailing check icon
  (upstream delegate has none).
- `MenuItem.qml` / `MenuCheckboxItem.qml` / `MenuRadioItem.qml`
  / `Select.qml` / `Combobox.qml`: popover item highlight is
  the ghost foreground-alpha wash instead of `accent`.
- `AccordionItem.qml`: expanded body paddings are symmetric
  `space2` top and bottom (upstream: no top padding, bottom
  `space2 + space4` — collapsed so strips sit tighter in the
  kanji dialog).
- `HoverCard.qml`: added `openCard()`/`closeCard()` for
  externally positioned triggers (the kanji hover controller
  places the anchor under a stationary pointer, which its
  HoverHandler alone never reacts to).

## Gate exemption

`scripts/check-file-lines.sh` excludes this directory: vendored
upstream code is exempt from the 400-line limit (some upstream
files exceed it). Do not hand-edit vendored files beyond the
patches above; re-vendor by re-copying upstream and reapplying.
