//! Starting the updater (`vellum_update::Updater`) when a desktop host runs the library as the
//! whole desktop app. It polls for a newer version and downloads it into the update folder,
//! where the host finds it at the next swap. The updater wakes the app (`GroupOptions::wake`)
//! when a download starts or ends and when a version is ready, so that the start screen's update
//! notice and the swap follow at once.
//!
//! The updater uses the compiled origin and keys. The packaged-host check builds the library
//! with a feature that lets it poll a local server with a key created for that run.

use std::path::{Path, PathBuf};

use app_client::settings::Locale;
use vellum_host::Wakeup;
use vellum_update::fetch::Ureq;
use vellum_update::{Config, GroupOptions, Layout, Severity, Updater};

mod locale;
pub(crate) use locale::LocaleAssets;

use crate::app::swap::SwapWatch;
use crate::app::swap::check::InGame;
use crate::ffi::VELLUM_INTERFACE_MAJOR;

/// The first host interface whose host runs the resume check (`--check-resume`) that a swap
/// in the middle of a game needs: `2 << 16 | 13`.
pub(crate) const HOST_RUNS_RESUME_CHECK: u32 = VELLUM_INTERFACE_MAJOR << 16 | RESUME_CHECK_MINOR;

/// The host interface minor that added the resume check.
const RESUME_CHECK_MINOR: u32 = 13;

#[cfg(feature = "tools")]
thread_local! {
    static DISABLED_FOR_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Prevents apps started on the calling test thread from polling the release server.
#[cfg(feature = "tools")]
pub fn disable_updater_for_test() {
    DISABLED_FOR_TEST.set(true);
}

/// The updater for a desktop host whose data folder is `data_dir` (or the installed app's when
/// the host named none, as the host itself chooses) and whose running version's files are in
/// `version_dir`. `None` when this build has no update host or key, or the platform has no
/// updates. With it comes the watch that asks the host to swap to the version it has ready.
pub(crate) fn start(
    data_dir: &Path,
    version_dir: Option<&Path>,
    locale: Locale,
    wake: Option<Wakeup>,
    in_game_replays: Option<PathBuf>,
) -> Option<(Updater, SwapWatch)> {
    #[cfg(feature = "tools")]
    if DISABLED_FOR_TEST.get() {
        return None;
    }
    let base = if data_dir.as_os_str().is_empty() {
        vellum_update::installed_base()?
    } else {
        data_dir.to_owned()
    };
    let layout = Layout::running(&base);
    let sha = env!("VELLUM_COMMIT");
    let mut config = Config::compiled(
        layout.clone(),
        sha,
        running_serial(version_dir),
        VELLUM_INTERFACE_MAJOR,
    )?;
    config.report = journal;
    #[cfg(feature = "test-service-endpoints")]
    let http = match std::env::var("VELLUM_TEST_UPDATE_ORIGIN") {
        Ok(origin) => {
            let public_key = std::env::var("VELLUM_TEST_UPDATE_PUBLIC_KEY").ok()?;
            config.keys =
                vellum_update::Keys::one(vellum_update::PublicKey::parse(&public_key).ok()?);
            config.origin = origin;
            Ureq::for_test_origin(sha, &config.origin)
        }
        Err(_) => Ureq::new(sha),
    };
    #[cfg(not(feature = "test-service-endpoints"))]
    let http = Ureq::new(sha);
    let updater = Updater::start_with_groups(
        config,
        Box::new(http),
        vellum_host::utility_thread,
        Some(GroupOptions {
            running_dir: version_dir.map(Path::to_path_buf),
            wanted: locale::groups(locale),
            wake,
        }),
    );
    // The swap watch asks the host to change to the version the updater has ready.
    let swap = SwapWatch::new(
        Box::new(updater.signals()),
        sha,
        Some(layout.current_file()),
    )
    .with_serial(running_serial(version_dir));
    // In a game, the swap waits for the new version to replay the game's save in a child
    // process of the host, which is this process's executable.
    let swap = match in_game_replays.zip(std::env::current_exe().ok()) {
        Some((replays, host)) => swap.with_in_game(InGame::new(
            &base,
            replays,
            u32::from(vellum_session::replay::FORMAT_VERSION),
            host,
        )),
        None => swap,
    };
    Some((updater, swap))
}

/// Writes what the updater reports to the app's log under the source `update`, so that the log
/// says when each poll ran, how large a new version was and how long its download took.
fn journal(severity: Severity, message: &str, data: serde_json::Value) {
    match severity {
        Severity::Info => vellum_session::journal::info("update", message, data),
        Severity::Warn => vellum_session::journal::warn("update", message, data),
    }
}

/// The manifest serial of the running version: the one in its folder's `manifest.json`, or
/// zero when the host named no folder or its manifest cannot be read. The updater also takes
/// the serial in `current.json`, whichever is higher.
pub(crate) fn running_serial(version_dir: Option<&Path>) -> u64 {
    version_dir
        .and_then(|dir| std::fs::read(dir.join(vellum_update::paths::MANIFEST)).ok())
        .and_then(|bytes| vellum_update::manifest::parse(&bytes).ok())
        .map_or(0, |manifest| manifest.serial)
}
