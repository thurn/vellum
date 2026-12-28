//! The wait for a tree's build directories before a cloud build pack replaces them.

use std::fs;
use std::path::Path;
use std::time::Duration;

use ignite_core::ids::TreeId;

use super::super::Trees;
use super::super::slots::try_exclusive;
use super::Outcome;

/// What [`lock_for_pack`] found.
pub(super) enum PackLock {
    /// The lock, and the last command that it had to wait for, if any.
    Held(fs::File, Option<String>),
    /// The command of another verb that is using the tree.
    InUse(String),
    /// The unpack would change nothing, so it left the directories to `blocker`.
    Unneeded {
        blocker: String,
        waited: bool,
        outcome: Outcome,
    },
}

/// The command that holds the build directories.
pub(in crate::trees) struct Blocker {
    pub(in crate::trees) description: String,
    /// Whether one of the holders is a build, which leaves newer outputs when it succeeds.
    pub(in crate::trees) building: bool,
}

/// Serializes changes to a cloud pack's outputs and staging directory with commands using
/// the tree. Mark the tree as seeding only after this lock is held. A managed build already
/// holding a shared lock can still need to start its supervisor, which waits for that mark.
///
/// It waits for the calling verb's own checks and builds, which end by themselves. It never
/// waits for a command that another verb started, because a pack only saves compiling, and that
/// command can last for hours or be waiting for the caller. `ignite run -- <script>` holds the
/// lock until the script ends, so when the script ran `ignite test`, the test's build waited here
/// for the run, and the run for the test. On December 24 three such pairs stood still for 28 to
/// 117 minutes.
///
/// While the directories are in use, it asks `unneeded` whether the unpack would change nothing,
/// and then does not wait. Four landings on December 27, 2026 waited 269 to 418 seconds each for
/// commands of their own, and two of them are known to have taken no pack afterwards.
pub(super) fn lock_for_pack(
    trees: &Trees,
    checkout: &Path,
    tree: &TreeId,
    mut unneeded: impl FnMut(&Blocker) -> Result<Option<Outcome>, String>,
) -> Result<PackLock, String> {
    let activity = crate::steps::current();
    let mut waiting: Option<crate::steps::Waiting> = None;
    let mut last: Option<String> = None;
    loop {
        if activity
            .as_ref()
            .is_some_and(|activity| activity.cancelled())
        {
            return Err(format!(
                "stopped waiting to unpack a cloud build pack in {tree}"
            ));
        }
        if let Some(lock) = try_exclusive(checkout).map_err(|error| error.to_string())? {
            return Ok(PackLock::Held(lock, last));
        }
        let own = activity.as_ref().and_then(|activity| activity.handle());
        if let Some(command) = trees.command_of_another(checkout, own.as_ref()) {
            return Ok(PackLock::InUse(command));
        }
        let blocker = trees.directory_holder(checkout).unwrap_or_else(|| Blocker {
            description: "a command that left no record".to_owned(),
            building: false,
        });
        if let Some(outcome) = unneeded(&blocker)? {
            return Ok(PackLock::Unneeded {
                blocker: blocker.description,
                waited: last.is_some(),
                outcome,
            });
        }
        if last.as_ref() != Some(&blocker.description) {
            let what = format!(
                "commands using the build directories in {tree} before unpacking a cloud build \
                 pack: {}",
                blocker.description
            );
            match &waiting {
                Some(waiting) => waiting.update(&what, None, None),
                None => waiting = Some(crate::steps::waiting(what)),
            }
            last = Some(blocker.description);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}
