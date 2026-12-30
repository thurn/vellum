//! Deleting one whole output directory while other commands use the tree.

use std::collections::BTreeSet;
use std::fs::TryLockError;

use ignite_core::ids::TreeId;
use ignite_core::traits::Result;

use crate::build::{Use, outputs_overlap, try_outputs};
use crate::trees::seed_pack;

use super::super::seed::tree_locks;
use super::super::{Seeding, Trees, disk};
use super::command_lock;

impl Trees {
    /// Deletes the output directory `output` of `tree`, unless a command uses it. Other commands
    /// may run in the tree meanwhile: a command that uses `output` holds its lock, and Cargo
    /// holds the locks in its profiles. A check that was told its products are built, and has
    /// yet to take their locks, sees the changed command lock and asks again. Returns the bytes
    /// freed, or 0 when `output` is absent or in use.
    ///
    /// The bytes of a file with a hard link outside `output` are not freed and not counted. A
    /// caller that goes on to delete the directory with the other links still needs these gone.
    pub(crate) fn discard_output(&self, tree: &TreeId, output: &str) -> Result<u64> {
        self.discard(tree, output, None)
    }

    /// As [`Self::discard_output`], but leaves an output whose deletion would free almost
    /// nothing, because its files are hard links to ones that stay. Such an output is added to
    /// `linked`, and one that is already there is not measured again.
    pub(crate) fn discard_unlinked(
        &self,
        tree: &TreeId,
        output: &str,
        linked: &mut BTreeSet<String>,
    ) -> Result<u64> {
        if linked.contains(output) {
            return Ok(0);
        }
        self.discard(tree, output, Some(linked))
    }

    fn discard(
        &self,
        tree: &TreeId,
        output: &str,
        linked: Option<&mut BTreeSet<String>>,
    ) -> Result<u64> {
        let Some(path) = self.path(tree) else {
            return Ok(0);
        };
        if Seeding::involves(&path) {
            return Ok(0);
        }
        // The shared lock keeps out a cleanup of the whole tree, which needs it exclusively.
        let mut lock = command_lock(&path)?;
        match lock.try_lock_shared() {
            Ok(()) => (),
            Err(TryLockError::WouldBlock) => return Ok(0),
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        let name = [output.to_owned()];
        let Some(dir) = disk::directories(&path, &name.clone().into())
            .pop()
            .filter(|dir| std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()))
        else {
            return Ok(0);
        };
        // A build may hold the lock of a parent or child of the directory being removed.
        let overlapping = self.config().compiled_outputs.get();
        let locks: Vec<_> = overlapping
            .iter()
            .filter(|dir| outputs_overlap(dir, output))
            .cloned()
            .chain(name)
            .collect();
        let Some(_unused) = try_outputs(&path, Some(&locks), &Use::Replace)? else {
            return Ok(0);
        };
        let Some(_no_cargo) = tree_locks(&disk::profile_dirs(&dir))? else {
            return Ok(0);
        };
        let _step = crate::steps::during(format!("discarding {output} in {tree} for disk space"));
        let freeable = disk::Freeable::measure(std::slice::from_ref(&dir))?;
        if let Some(linked) = linked
            && freeable.is_worthless()
        {
            linked.insert(output.to_owned());
            return Ok(0);
        }
        let bytes = freeable.bytes();
        self.invalidate_outputs(tree, &mut lock)?;
        let mut removed = Ok(());
        self.releasing_outputs(&mut || removed = disk::remove_output(&dir));
        removed?;
        seed_pack::discarded(&path, output);
        self.freed_beside_trim(tree, bytes);
        self.report_cleanup(format!(
            "discarded {output} in {tree} to keep incremental caches ({bytes} bytes)"
        ));
        let family = Some("idle compiler outputs".to_owned());
        self.record_tree_event(&self.lock(), tree, "clean", family, Some(bytes), None);
        Ok(bytes)
    }
}
