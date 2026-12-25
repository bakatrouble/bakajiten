//! What the manager reports under the file list.

/// The state of the manager as the user is told about it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Idle,
    /// Every required file is present.
    Ready,
    /// This many required files are absent.
    Missing(usize),
    Checking,
    UpToDate,
    /// This many files have a newer remote version.
    Updates(usize),
    Downloading,
    Downloaded(String),
    Removed(String),
    Cleared,
    DownloadFailed(String),
    CheckFailed(String),
    OpenFailed(String),
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

impl Status {
    /// The message shown for the status; empty when there is none.
    pub fn message(&self) -> String {
        match self {
            Self::Idle => String::new(),
            Self::Ready => "All required dictionaries are ready.".into(),
            Self::Missing(n) => format!("{n} required file{} missing.", plural(*n)),
            Self::Checking => "Checking for updates…".into(),
            Self::UpToDate => "Everything is up to date.".into(),
            Self::Updates(n) => format!("{n} update{} available.", plural(*n)),
            Self::Downloading => "Downloading…".into(),
            Self::Downloaded(file) => format!("{file} ready."),
            Self::Removed(file) => format!("{file} removed."),
            Self::Cleared => "Cached files cleared.".into(),
            Self::DownloadFailed(e) => e.clone(),
            Self::CheckFailed(e) => format!("Check failed: {e}"),
            Self::OpenFailed(e) => format!("Cannot open the data directory: {e}"),
        }
    }

    /// Whether the status reports a failure.
    pub fn is_failure(&self) -> bool {
        matches!(self, Self::DownloadFailed(_) | Self::CheckFailed(_) | Self::OpenFailed(_))
    }
}
