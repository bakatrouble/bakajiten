//! Shared backend state for the qtbridge frontend, built directly on
//! the core `dict` crate (`dict::gloss`, `dict::kanji`) — no
//! UniFFI/FFI modules involved.
//!
//! Handwriting recognition is not stored here: it runs on mlkit-ink
//! language packs (see `lib/librecognizer`), downloaded at runtime
//! rather than packed into the data dir.
//!
//! Artifacts resolve from the data dir exactly like `DataPaths`:
//! `BAKAJITEN_DATA_DIR` wins outright, otherwise the `./data` tree
//! next to the workspace is used.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use dict::gloss::{
    ArchivedDictIndex, GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC, GLOSS_KOKUGO_MAGIC, gloss_header,
    index_section,
};
use dict::kanji::{KanjiFile, kanji_from_bytes};

pub const REQUIRED_FILES: [&str; 2] = ["jmdict.bin", "kanji.bin"];
pub const OPTIONAL_FILES: [&str; 2] = ["jmnedict.bin", "kokugo.bin"];

/// Artifact directory: override wins, else the repo `./data` tree.
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("BAKAJITEN_DATA_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    // Debug builds keep the repo-relative `./data` (dev + tests);
    // release builds use the per-user data dir so a launcher's
    // working directory never decides where data lives.
    if cfg!(debug_assertions) {
        return PathBuf::from("data");
    }
    dirs::data_dir()
        .map(|dir| dir.join("bakajiten"))
        .unwrap_or_else(|| PathBuf::from("data"))
}

pub fn data_file(name: &str) -> PathBuf {
    data_dir().join(name)
}

/// Human label per artifact (mirrors `DataPaths::displayName`).
pub fn display_name(file: &str) -> &'static str {
    match file {
        "jmdict.bin" => "English (JMdict)",
        "jmnedict.bin" => "Names (JMnedict)",
        "kokugo.bin" => "Kokugo",
        "kanji.bin" => "Kanji",
        _ => "Unknown",
    }
}

/// One mapped gloss artifact (JMdict, JMnedict, or kokugo).
pub struct NativeDict {
    map: memmap2::Mmap,
}

impl NativeDict {
    fn load(path: &Path) -> Option<Self> {
        let file = std::fs::File::open(path).ok()?;
        // SAFETY: read-only mapping of a file we never write; the
        // pack output is immutable once written.
        let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
        let magic = [GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC, GLOSS_KOKUGO_MAGIC]
            .into_iter()
            .find(|m| map.get(..4) == Some(m.as_slice()))?;
        // Header gate (magic, version, exact length) — instant.
        gloss_header(&map, magic).ok()?;
        // Full validation once, up front: later views are unchecked
        // (same contract as the UniFFI `Dictionary` handle).
        dict::gloss::gloss_view(&map, magic).ok()?;
        Some(Self { map })
    }

    /// Borrowed index (unchecked: header-checked and validated at
    /// load, storage owned and immutable).
    #[allow(
        clippy::expect_used,
        reason = "load() validated the artifact header before constructing"
    )]
    pub fn view(&self) -> &ArchivedDictIndex {
        // SAFETY: same contract as above.
        unsafe { rkyv::access_unchecked(index_section(&self.map).expect("header checked")) }
    }

    pub fn blob(&self) -> &[u8] {
        dict::gloss::sections_unchecked(&self.map)
            .map(|(_, blob)| blob)
            .unwrap_or_default()
    }

    pub fn count(&self) -> usize {
        self.view().len()
    }
}

/// Owned kanji file (one decode at load; no borrowed views).
pub struct NativeKanji {
    pub file: KanjiFile,
}

impl NativeKanji {
    fn load(path: &Path) -> Option<Self> {
        let bytes = std::fs::read(path).ok()?;
        // Owned decode tolerates unaligned input — no mmap needed.
        let file = kanji_from_bytes(&bytes).ok()?;
        Some(Self { file })
    }
}

pub struct Store {
    pub words: Option<Arc<NativeDict>>,
    pub names: Option<Arc<NativeDict>>,
    pub kokugo: Option<Arc<NativeDict>>,
    pub kanji: Option<Arc<NativeKanji>>,
}

impl Store {
    pub fn load(dir: &Path) -> Self {
        Self {
            words: NativeDict::load(&dir.join("jmdict.bin")).map(Arc::new),
            names: NativeDict::load(&dir.join("jmnedict.bin")).map(Arc::new),
            kokugo: NativeDict::load(&dir.join("kokugo.bin")).map(Arc::new),
            kanji: NativeKanji::load(&dir.join("kanji.bin")).map(Arc::new),
        }
    }

/// Handle for one scope index: 0 English, 1 Names, 2 Kokugo.
    pub fn scope(&self, index: usize) -> Option<Arc<NativeDict>> {
        match index {
            0 => self.words.clone(),
            1 => self.names.clone(),
            _ => self.kokugo.clone(),
        }
    }

    /// Assign freshly loaded dictionaries: fill still-`None`
    /// slots, and replace the slots for `force` files (just
    /// downloaded — their previous in-memory copy is stale).
    pub fn assign_loaded(&mut self, loaded: &LoadedDicts, force: &[String]) {
        if self.words.is_none() {
            self.words = loaded.words.clone();
        }
        if self.names.is_none() {
            self.names = loaded.names.clone();
        }
        if self.kokugo.is_none() {
            self.kokugo = loaded.kokugo.clone();
        }
        if self.kanji.is_none() {
            self.kanji = loaded.kanji.clone();
        }
        for file in force {
            match file.as_str() {
                "jmdict.bin" if loaded.words.is_some() => self.words = loaded.words.clone(),
                "jmnedict.bin" if loaded.names.is_some() => self.names = loaded.names.clone(),
                "kokugo.bin" if loaded.kokugo.is_some() => self.kokugo = loaded.kokugo.clone(),
                "kanji.bin" if loaded.kanji.is_some() => self.kanji = loaded.kanji.clone(),
                _ => {}
            }
        }
    }

    /// True when any dictionary slot is still unloaded.
    pub fn any_missing(&self) -> bool {
        self.words.is_none() || self.names.is_none() || self.kokugo.is_none() || self.kanji.is_none()
    }

    pub fn missing_required(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.words.is_none() {
            out.push("jmdict.bin");
        }
        if self.kanji.is_none() {
            out.push("kanji.bin");
        }
        out
    }
}

/// Dictionaries loaded off-thread by `load_missing`.
pub struct LoadedDicts {
    pub words: Option<Arc<NativeDict>>,
    pub names: Option<Arc<NativeDict>>,
    pub kokugo: Option<Arc<NativeDict>>,
    pub kanji: Option<Arc<NativeKanji>>,
}

/// Load every dictionary from the data dir (worker-thread use:
/// full validation takes seconds on large artifacts).
pub fn load_missing() -> LoadedDicts {
    let dir = data_dir();
    LoadedDicts {
        words: NativeDict::load(&dir.join("jmdict.bin")).map(Arc::new),
        names: NativeDict::load(&dir.join("jmnedict.bin")).map(Arc::new),
        kokugo: NativeDict::load(&dir.join("kokugo.bin")).map(Arc::new),
        kanji: NativeKanji::load(&dir.join("kanji.bin")).map(Arc::new),
    }
}

static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

/// Global store, loaded once from the data dir.
pub fn store() -> &'static Mutex<Store> {
    STORE.get_or_init(|| Mutex::new(Store::load(&data_dir())))
}

/// Process-wide serialization for tests that mutate
/// `BAKAJITEN_DATA_DIR` (env vars are per-process but shared by all
/// test threads; a per-module lock cannot stop cross-module races).
#[allow(
    dead_code,
    reason = "integration tests lock via the lib crate copy; the bin copy is unused"
)]
pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
