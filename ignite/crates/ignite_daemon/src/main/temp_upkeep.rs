//! Deletes the scratch folders that Ignite's own tests leave in the system's temporary directory
//! (see [`ignite_core::test_files::temp_dir`]). Each test process makes one and none removes it,
//! so a machine that runs the tests all day gains tens of thousands a day until its disk is full.

use std::thread;
use std::time::{Duration, SystemTime};

use ignite_core::test_files;

use super::loops::Parts;

/// How long after the daemon starts the first pass runs. The daemon restarts on every update, so
/// waiting a whole period first could mean no pass ever ran.
const FIRST_AFTER: Duration = Duration::from_mins(10);
/// How often a pass runs after the first.
const EVERY: Duration = Duration::from_hours(1);
/// How long a folder is kept after it last changed: far longer than a test runs, and long enough
/// to look at what a failed test left.
const KEEP: Duration = Duration::from_hours(6);
/// How long a pass may go unfinished before `ignite doctor` calls the loop stuck. The first pass
/// on a machine that never had one may delete over a million folders.
const STALLS_AFTER: Duration = Duration::from_hours(6);

impl Parts {
    /// Deletes the tests' old scratch folders every [`EVERY`].
    pub(super) fn spawn_temp_upkeep(&self) {
        self.start_loop("ignite-temp-upkeep", STALLS_AFTER, move |ticker| {
            thread::sleep(FIRST_AFTER);
            // The tests run as the daemon's commands, which inherit its temporary folder.
            #[allow(clippy::disallowed_methods)]
            let temp = std::env::temp_dir();
            loop {
                ticker.round(|| {
                    crate::steps::step("deleting old test folders");
                    let removed = test_files::remove_old_temp_dirs(&temp, SystemTime::now(), KEEP)
                        .map_err(|error| format!("listing {}: {error}", temp.display()))?;
                    if removed.folders > 0 || removed.failed > 0 {
                        eprintln!(
                            "ignite: deleted {} old test folders in {}, {} could not be deleted",
                            removed.folders,
                            temp.display(),
                            removed.failed
                        );
                    }
                    Ok(())
                });
                thread::sleep(EVERY);
            }
        });
    }
}
