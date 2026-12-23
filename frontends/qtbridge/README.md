# `bakajiten-qtbridge` — Qt Quick frontend over `qtbridge`

Pure-Rust Qt Quick frontend for bakajiten, built on the
[Qt Bridge for Rust](https://code.qt.io/cgit/qt/qtbridge-rust.git/)
(`qtbridge` 0.4.1, Qt 6.10+). No C++ anywhere: QML views over Rust
backends that call `libdict` / `librecognizer` directly as Rust
libraries (native `gloss` / `kanji` / `rank` APIs — no UniFFI/FFI
modules, no cdylib, no codegen).

One-to-one port of `frontends/qt` (Widgets): same screens, same
behaviors, adapted to Qt Quick.

## Layout map (`src/qml/` ↔ Widgets `.ui`)

| QML | Widgets | Notes |
|---|---|---|
| `Main.qml` | `MainWindow.ui` | 1100×750 `ApplicationWindow`, File/Help menus (Check-for-Updates hidden in dev builds, like the Widgets shell), central `DictionaryView` |
| `DictionaryView.qml` | `DictionaryWidget.ui` | kana/latin Japanese/meaning toggle + `?+`/`+?` affix toggles (prefix on by default, 40 px icon-only at 100 %, scaled with the interface), ✎ panel button, search field with in-field clear button, English/Names/Kokugo scope (one dictionary at a time), results + article splitter, status line, 1 px toolbar separator |
| `ResultsTable.qml` | `DictionaryTable` | shared proper `TableView` + header view used by the main view and the kanji Words tab: `setColumnWidth` columns with overlay resize grips (persisted), gridlines, hover wash + kanji hover card, accent selection with white ink, uniform single-line rows (30 px at 100 %, overflow elides — the article pane has the full text). Cell delegates read widths from root state — view-method calls collapse inside cell delegates |
| `CandidateStrip.qml` | `CandidateList` | shared horizontal strip: recognizer candidates + kanji Similar/Parts/Part-of |
| `MButton.qml` + `Theme.qml` | Muse `FlatButton` + appshell theme | radius 3, 1 px stroke, 132/36 dialog buttons, 40 px toolbar boxes; Audacity `dark.cfg`/`light.cfg` tokens (accent `#926BFF`, surfaces `#2F353B`…), every font behind `fontScale` |
| `ArticlePane.qml` | `ArticleView` + `ArticleRuns` + `RubyLabel` | furigana heading (ruby spans paint small above kanji, kana plain, one line — Qt has no native ruby), reading hidden when identical, senses as `RunFlow` runs, other forms |
| `RecognizerPanel.qml` | `RecognizerWidget.ui` | floating plain child (no `Qt::Window` flag, anchored under ✎), canvas + toolbar (×, 田 grid, あ kana, ↩, ↪, 消) + candidate strip + match-time status, corner resize grip with square-canvas snapping (snap inputs captured at press so async layouts can't feed back and jitter; size persists), soft drop shadow, toolbar gaps drag-move |
| `HandwritingCanvas.qml` | `CanvasWidget` | 0..255 pen space, dark paper, grid, amber open stroke; zero-size/non-finite guards so transient layout sizes can't fling strokes |
| `KanjiDialog.qml` | `KanjiDialog.ui` | modeless Info tab (stroke diagram + details + playback that restarts from 0 at the end), Words tab reusing `ResultsTable`, Similar/Parts/Part-of `CandidateStrip`s with window resize, Esc closes |
| `KanjiStrokeView.qml` | `KanjiStrokeView` | dark SOD with numbered badges |
| `KanjiHover.qml` + `KanjiHoverCard.qml` | `KanjiHover` + `KanjiTooltip` | one shared card per window, driven by global hover moves: widget under cursor → character under cursor (measured, scroll-aware); press/scroll/leave/deactivate dismiss. The card is a real `Qt.ToolTip` window (kanji only — kana/latin/digits never pop) that may overflow the application window |
| `RunFlow.qml` | `RunLabel` | article senses as zkanji-ordered runs (number, tags, gloss, field, meta links, notes, sources) with tag tooltips and lookup clicks, wrapped per line; `RubyLabel.qml` renders furigana spans |
| `RubyLabel.qml` | `RubyLabel` | furigana spans with per-character hit-testing |
| `SettingsDialog.qml` | `SettingsDialog.ui` | modal, categories + pages, Audacity-style headed sections with 1 px separators (never a table), 25%-step scale slider, theme combo (applied on restart via Quick Controls style), readings combo (Kana/Hepburn/Kunrei transliterates ruby + reading), dirty-gated Apply, restart notice on scale/style, Esc closes |
| `DictionariesDialog.qml` | `DictionaryManagerDialog.ui` | modal, Required/Optional rows, per-file status + versions, `.bin.gz` download, remove, worker-thread update check with 20 s timeout, Esc closes |

## Behavior parity notes

- Search tiering mirrors `DictionaryModel`: exact + class-verified
  deinflected hits share one frequency bucket, then edge-partials;
  `Exact` skips deinflection. Rows shape lazily on paint
  (`ShapeBackend::shape_for`, like `rowAt`), with the same inline
  runs (green pos/inflection, dim misc, red `kana`, blue field),
  green match highlight, green deinflected tint, dim kana-only rows.
- Status line: `{n} entries · {Scope}` idle, `{n} hit(s) · {ms} ms`
  after search.
- Romaji input is total and infallible (batch converts on submit in
  Japanese mode; meaning mode edits verbatim); backspace deletes the
  whole display char.
- Candidates accept on click; double-click a cell/article heading
  opens the modeless kanji dialog (kanji-only filter); Words-tab
  clicks search through.
- QML slot names are the Rust snake_case names verbatim
  (`submit_search`, not `submitSearch`); properties use the declared
  `qproperty!` names (`scopeIndex`, `darkTheme`, …).

## Backend map (`src/*.rs` ↔ `frontends/qt/src/`)

- `store.rs` — `DataPaths` + `DictStore` ownership (mmap artifacts,
  `BAKAJITEN_DATA_DIR` override).
- `model_fetch.rs` — the dl.google.com Japanese pack table +
  download/verify/unpack into `<data>/mlkit-ink` (the crate never
  downloads; this frontend owns its fetch like the Widgets
  `DataDownloader` path does).
- `search.rs` — native `dict::gloss` tiered search + row shaping
  (`gloss::display` policy on native records).
- `dict_backend.rs` — `DictionaryWidget` + `SearchStore` + `KanaInput`
  (`QTableModel` of index hits; row contents shape on demand through
  the separate `ShapeBackend`).
- `shape_backend.rs` — `DictionaryModel::rowAt` + `MeaningBuilder`
  runs as HTML roles.
- `recognizer_backend.rs` — `RecognizerWidget` + `Strokes`
  (synchronous full-bank match, undo/redo vector moves).
- `kanji_backend.rs` — `KanjiDialog` + `KanjiInfo` + `KanjiHover`
  record access.
- `settings_backend.rs` + `settings.rs` — `SettingsDialog` +
  `AppSettings` (same `settings.yaml`, same keys/defaults).
- `data_backend.rs` — `DictionaryManagerDialog` + manifest check +
  `.bin.gz` download (atomic tmp+rename) + remove.
- `words_backend.rs` — kanji Words tab (`QTableModel` of record
  indices, same roles as the main table so the shared delegate
  binds identically).

## Gotchas (verified the hard way)

- QML `Text` defaults to the system palette ink, which is near-black
  under Xvfb — invisible on dark surfaces. Every text element sets an
  explicit theme `color` (delegates switch to white when selected).
- Inside `TableView` cell delegates, `table.columnWidth()` collapses
  the item width (same call works in the header delegate). Size cell
  content from `root.colWidths` / `root.width` instead; keep
  `setColumnWidth` for the actual layout.
- Header `textRole` must name a real model role (`idx`); the
  `"display"` default logs a warning per header cell.

## Tests

```sh
cargo test -p bakajiten-qtbridge            # 61 tests: units + flows + QML statics
BAKAJITEN_E2E=1 cargo test -p bakajiten-qtbridge --test e2e_app   # headless boot smoke (Xvfb :99)
bash frontends/qtbridge/tests/e2e_smoke.sh  # same smoke, standalone
```

## Build & run

Qt 6.10+ with `qmake` on `PATH` (`qtbase`, `qtbase-private`,
`qtdeclarative` dev packages), Rust ≥ 1.88:

```sh
export PATH=/usr/lib/qt6/bin:$PATH   # whichever Qt you link
cargo build -p bakajiten-qtbridge
BAKAJITEN_DATA_DIR=/path/to/data ./target/debug/bakajiten-qtbridge
```

Headless runs need a real X server the same way the Widgets tests
do (`QT_QPA_PLATFORM=xcb` under Xvfb; offscreen never paints):

```sh
env -u WAYLAND_DISPLAY DISPLAY=:99 QT_QPA_PLATFORM=xcb ./target/debug/bakajiten-qtbridge
```

QML slot names are snake_case as written in Rust; a wrongly-cased
call fails silently (failed object creation quits the app with code
0 and no message — validate new views with `qml` + QML stubs first).
