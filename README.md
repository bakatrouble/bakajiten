# bakajiten

Japanese dictionary lookup with handwriting recognition, built on a shared
Rust backend with Qt, Android, and Web frontends.

Type a word, draw a kanji, or search by English meaning. Results rank
by frequency; conjugated forms deinflect to their
dictionary entries; hovering any kanji shows its readings at a glance
and double-click opens the full information dialog.

## Features

- **Tiered search** — exact, prefix, suffix, and substring modes over
  Japanese headwords and readings, plus English-meaning search and a
  names scope (JMnedict) alongside the monolingual kokugo corpus
- **Deinflection** — conjugated verbs and adjectives resolve to their
  dictionary forms with the reason chain shown (~375 rules)
- **IME-style kana input** — romaji converts live as you type
- **Handwriting recognition** — draw on the canvas; mlkit-ink
  (ML Kit Digital Ink Recognition, reimplemented outside the SDK)
  decodes the ink. The Japanese pack downloads from Google via the
  Dictionaries dialog (~15 MB) and decodes offline afterwards
- **Kanji deep-dives** — hover cards everywhere, stroke-order diagrams
  with playback, parts/similar/part-of browsers, JLPT and grade data
- **Offline data** — memory-mapped artifacts built from open sources;
  virtualized lists stay smooth at any result count

## Download

Prebuilt frontend releases are published by CI. The Qt workflow publishes
desktop artifacts, Android publishes APKs, and Web deploys the Pages site.

Frontend releases use separate tag namespaces:

- `qt-v*` — Qt desktop releases
- `android-v*` — Android releases

Web deployments run from pushes to `master` and data-release dispatches.

## Building from source

Build the dictionary data first (one time, ~10 min — bulk sources
download into `dataimports/`, packed artifacts land in `data/`):

```sh
cargo run -p utils --bin fetch-data -- --out-dir dataimports
cargo run --release -p utils --bin fetch-data -- --kokugo-out dataimports/kokugo/kokugo.jsonl --fetch
cargo run --release -p utils --bin pack-data -- --kanjivg dataimports/kanjivg \
    --kanjidic dataimports/kanjidic2.xml --kanji-out data/kanji.bin \
    --jmdict dataimports/JMdict.xml --jmdict-out data/jmdict.bin \
    --jmnedict dataimports/JMnedict.xml --jmnedict-out data/jmnedict.bin \
    --kokugo dataimports/kokugo/kokugo.jsonl --kokugo-out data/kokugo.bin
```

Desktop app (Qt6, C++26, `uniffi-bindgen-cpp` on PATH, system yaml-cpp):

```sh
git clone git@github.com:bakatrouble/bakajiten.git
cmake -S frontends/qt -B frontends/qt/build
cmake --build frontends/qt/build
cd frontends/qt && ./build/bakajiten
```

Android (JDK 17, Android SDK/NDK, Rust, `uniffi` 0.31, and `cargo-ndk`):

```sh
cd frontends/android
./gradlew :app:testDebugUnitTest
./gradlew :app:assembleDebug
```

Web (Bun or pnpm, Node-compatible tooling, and a WASM Rust target):

```sh
cd frontends/web
pnpm install
pnpm build
pnpm test
```

Tests: `ctest` in a configured Qt build directory, `cargo test` for Rust,
the Android Gradle unit tests, and the Web Vitest suite.

## Data sources

| Source | Used for | License |
|---|---|---|
| [JMdict / JMnedict / KANJIDIC2](http://www.edrdg.org/) (EDRDG) | word, name, and kanji entries | CC-BY-SA |
| [Japanese Wiktionary](https://kaikki.org/jawiktionary/rawdata.html) via kaikki | kokugo definitions | CC-BY-SA 4.0 |
| [Japanese WordNet](https://bond-lab.github.io/wnja/) | kokugo backfill + relations | CC-BY 4.0 |
| [KanjiVG](https://kanjivg.tagaini.net/) | stroke data | CC-BY-SA 3.0 |
| JLPT levels (Jonathan Waller / Tanos) | word levels | CC-BY |

Inflection handling, ranking — and the interface itself —
follow [zkanji](https://github.com/z1dev/zkanji) by Sólyom Zoltán.

## Project structure

```text
lib/librecognizer/ handwriting recognition (thin wrapper around external/mlkit-ink)
lib/libdict/       dictionary storage + lookup, UniFFI boundary
utils/             data pipeline: fetch-data (incl. kokugo import), pack-data
frontends/qt/      Qt Widgets desktop app
frontends/android/ Android Compose app
frontends/web/     Vue/Vite web app
frontends/qtbridge/ shared Qt bridge/backend crate
dataimports/       bulk sources (not in git)
data/              packed artifacts (not in git)
```

All frontends are part of this repository. Their histories are preserved under
their respective `frontends/` paths, and the root workflows in
`.github/workflows/` build only the frontend affected by a change (or by a
shared backend change).

## Contributing

Issues and pull requests welcome. Please run the relevant suite
before submitting (`ctest` or `cargo test`) and keep
translation units small and single-purpose.

## License

MIT — see [LICENSE](LICENSE).
