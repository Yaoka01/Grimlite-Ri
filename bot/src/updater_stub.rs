//! No-op self-updater stub compiled when the `self-updater` feature is off
//! (the default for server/headless builds). Mirrors the public API of
//! `updater.rs`; `check_now`/`install_update` never touch the network or disk.

use parking_lot::Mutex;
use std::sync::Arc;

/// `false`: the real self-updater is not compiled into this build.
pub const ENABLED: bool = false;

/// Runtime kill-switch state (the updater is already disabled at compile time).
pub fn env_disabled() -> bool {
    true
}

pub const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/Froztt13/Grimlite-Ri/releases/latest";
pub const GITHUB_RELEASES_PAGE: &str = "https://github.com/Froztt13/Grimlite-Ri/releases/latest";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppFlavor {
    Desktop,
    Headless,
}

impl AppFlavor {
    pub fn asset_prefix(self) -> &'static str {
        match self {
            Self::Desktop => "grimlite-ri-",
            Self::Headless => "grimlite-headless-",
        }
    }

    pub fn app_bundle_name(self) -> &'static str {
        match self {
            Self::Desktop => "Grimlite Ri.app",
            Self::Headless => "Grimlite Ri Headless.app",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub body: String,
    pub html_url: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate {
        latest: String,
    },
    Available(ReleaseInfo),
    Downloading {
        progress: f32,
        downloaded: u64,
        total: u64,
    },
    Installing,
    ReadyToRestart,
    Failed {
        message: String,
        interactive: bool,
    },
}

#[derive(Clone)]
pub struct AppUpdater {
    flavor: AppFlavor,
    status: Arc<Mutex<UpdateStatus>>,
}

impl AppUpdater {
    pub fn new(flavor: AppFlavor) -> Self {
        Self {
            flavor,
            status: Arc::new(Mutex::new(UpdateStatus::Idle)),
        }
    }

    pub fn flavor(&self) -> AppFlavor {
        self.flavor
    }

    pub fn current_version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    pub fn status(&self) -> UpdateStatus {
        self.status.lock().clone()
    }

    pub fn has_modal_open(&self) -> bool {
        false
    }

    pub fn dismiss(&self) {
        *self.status.lock() = UpdateStatus::Idle;
    }

    pub fn skip_version(&self, _version: &str) {
        self.dismiss();
    }

    /// No-op: self-update checks are disabled in this build.
    pub fn check_now(&self, _interactive: bool) {}

    /// No-op: self-update installs are disabled in this build.
    pub fn install_update(&self, _release: ReleaseInfo) {
        *self.status.lock() = UpdateStatus::Failed {
            message: "Self-updater is disabled in this build.".into(),
            interactive: true,
        };
    }
}

/// Parses `MAJOR.MINOR.PATCH` (ignoring any `v` prefix or `-prerelease`/`+build` suffix).
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}
