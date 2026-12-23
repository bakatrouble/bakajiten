# Rust style guide

Adapted from the bakasync style guide to this repo's layout. Every rule
says how it is enforced: config, gate command, or review only. Where the
codebase predates a rule, the rule applies to new and touched code and
the known backlog is listed as a baseline that may only shrink.

## 1. Layout

- Rust crates: `lib/libdict` (lib target `dict`), `lib/librecognizer`
  (lib target `recognizer`), `utils` (data-pipeline binaries),
  `frontends/qtbridge` (untracked working frontend). One edition
  everywhere: workspace `edition = "2024"` (`[workspace.package]` in
  the root `Cargo.toml`), inherited per crate.
- Layering: storage and lookup live in `libdict`; the recognition
  engine in `librecognizer`; `utils` only drives import/packaging over
  those crates; frontends consume the crates' FFI/native surfaces and
  hold no engine logic of their own.
- Module layout: a folder with submodules uses `mod.rs`. Never create
  `foo.rs` beside a `foo/` folder. A folder holding only `mod.rs` with
  no submodules is folded into a single file instead.
- No `#[path]` attributes. No compatibility re-exports or facades:
  callers import from the real module path (the `ffi` modules'
  deliberate public surface is the exception).

## 2. Lints and checks

Enforced by config (`Cargo.toml` workspace lints + `clippy.toml`,
opted into per crate with `[lints] workspace = true`):

- `unwrap_used`, `expect_used`, `dbg_macro`, `todo`, `unimplemented`,
  `cognitive_complexity` and `allow_attributes_without_reason` are
  warnings — every `#[allow(...)]` carries a `reason = "..."` saying
  why. `clippy.toml` allows unwrap/expect/panic/dbg in tests and sets
  the cognitive-complexity threshold to 15; keep one decision point
  per helper where practical. The workspace is clippy-clean under
  these lints.
- Pre-approved pedantic allows, ready for the day pedantic is enabled:
  `doc_markdown`, `missing_errors_doc`, `missing_panics_doc`.

Not yet a gate (review only): clippy pedantic as a whole. The codebase
carries several hundred pedantic warnings (mostly `doc_markdown`,
`must_use_candidate`, cast lints); do not add new ones in touched
files, and fix the ones you are standing in.

Commands:

```sh
cargo clippy -p <crate> --all-targets
cargo test -p <crate>
```

Formatting follows `rustfmt.toml` (100 columns, shared with the C++
side). The workspace is not rustfmt-clean today — a whole-workspace
`cargo fmt --check` fails on pre-existing drift — so format the files
you touch and do not mass-reformat in unrelated changes.

## 3. Unsafe and errors

- No `unsafe` outside `libdict`'s storage boundary (mmap + unchecked
  rkyv views over header-checked, self-packed artifacts). Every
  `unsafe` block carries a `SAFETY:` comment stating the contract.
  `librecognizer`, `utils` and `qtbridge` stay safe by review.
- Each crate has its own error type (`DictError`, `RecognizerError`,
  per-binary errors in `utils`); errors are not merged into one global
  enum. FFI error payloads stay named fields (tuple variants emit
  invalid TypeScript).
- Libraries return errors; they do not log. The one exception is
  `libdict`'s corrupt-frame diagnostic on stderr in `entry_at`.

## 4. Size

- Soft cap of 200 lines per Rust file (stricter than bakasync's 400);
  one responsibility per file. Generated code exempt.
- Baseline (do not grow; split when next touched): `lib/libdict/src/ffi/tests.rs`,
  `lib/libdict/src/ffi/objects.rs`, `lib/libdict/src/ffi/records.rs`,
  `lib/libdict/src/gloss/tests.rs`, `lib/libdict/src/gloss/field.rs`,
  `lib/librecognizer/src/features.rs`, `lib/librecognizer/src/pack/recospec.rs`,
  `lib/librecognizer/src/pack/tflite.rs`, and the larger `utils`
  parsers/binaries (`pack-data/kokugo.rs`, `parsers/kanjidic.rs`,
  `parsers/kanjivg.rs`, `parsers/jmdict.rs`).

## 5. Tests

- Tests live in the crate's `tests/` directory as one integration
  test crate: `tests/main.rs` is the root (holding the
  `#![expect(clippy::expect_used / unwrap_used / cognitive_complexity, reason = ...)]`
  headers — only the ones that actually fire), and test bodies are
  submodules under `tests/cases/`. No `#[cfg(test)]` modules remain in
  `libdict`/`librecognizer`/`utils` src (bin-tested helpers live in
  the lib target, e.g. `utils::jlpt`, `utils::kokugo_sources`).
  Remaining exception: the untracked `frontends/qtbridge` frontend,
  whose in-src tests predate this rule.
- Tests drive the public entry point production calls; items are
  promoted to `pub` only where a moved test genuinely needs them.
  Test helpers live with the tests (`libdict::gloss::testhelp` is the
  documented exception: unconditional, used by the test crate).
- Lints relax in tests per `clippy.toml` (unwrap/expect/panic/dbg
  allowed in cfg(test) code) plus the `#![expect(...)]` headers on
  each test crate root.
- Gate: `./scripts/check-src-tests.sh` (ast-grep AST scan for
  `#[cfg(test)]`/`#[test]` in src trees). Currently fails on
  qtbridge's remaining in-src tests — that is the migration backlog.
- Gate: `./scripts/check-file-lines.sh` fails when any `.rs`/`.qml`
  file exceeds 400 lines beyond the ratchet baseline in
  `scripts/file-lines-baseline.txt` (legacy files may shrink, not
  grow; drop baseline lines as files are split).
- Gates: `./scripts/check-qmllint.sh` (qmllint over qtbridge app
  QML; backend types generated by `build.rs` via syn) and
  `./scripts/check-qmlformat.sh` (qmlformat; config in
  `frontends/qtbridge/src/qml/.qmlformat.ini`).
