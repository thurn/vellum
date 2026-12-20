//! The idle host of a verb process: landing trees are leased and freed through the daemon, so
//! that the tree is owned by the idle job's handle and a restarted daemon keeps it while the job
//! runs (see `crate::host`). Everything else is answered from the machine's trees as the daemon
//! would.

use std::path::PathBuf;
use std::sync::Arc;

use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::host::{LeaseLanding, LeaseLandingReply, ReleaseLanding};
use ignite_core::traits::Result;

use super::IdleHost;
use crate::verbproc::Remote;

/// How many landing trees idle work leaves free for landings and tip verification.
const KEEP_FREE: u32 = 1;

impl RemoteIdleHost {
    fn lease_keeping(
        &self,
        holder: &str,
        commit: &Commit,
        keep_free: u32,
    ) -> Result<Option<(TreeId, PathBuf)>> {
        let call = LeaseLanding {
            handle: self.remote.link.handle().clone(),
            holder: holder.to_owned(),
            commit: commit.clone(),
            keep_free,
            products: None,
            priority: None,
        };
        Ok(match self.remote.link.lease_landing(&call)? {
            LeaseLandingReply::Leased { tree, path, .. } => Some((tree, path)),
            LeaseLandingReply::Busy => None,
        })
    }
}

/// [`IdleHost`] for a verb process.
pub struct RemoteIdleHost {
    pub remote: Arc<Remote>,
    /// Answers what needs no lease: [`super::LiveHost`] in a verb process.
    pub local: Box<dyn IdleHost>,
}

impl IdleHost for RemoteIdleHost {
    fn counting_commit(&self, sha: &str) -> Result<Commit> {
        self.local.counting_commit(sha)
    }

    fn lease(&self, commit: &Commit) -> Result<Option<(TreeId, PathBuf)>> {
        self.lease_keeping(super::LANDING_HOLDER, commit, KEEP_FREE)
    }

    /// Takes the last free tree under [`super::AUDIT_HOLDER`]. The tree records the idle job's
    /// handle as its owner, which a landing that needs the tree asks to stop.
    fn lease_preemptible(&self, commit: &Commit) -> Result<Option<(TreeId, PathBuf)>> {
        self.lease_keeping(super::AUDIT_HOLDER, commit, 0)
    }

    /// Takes any free landing tree under [`super::SCOPED_HOLDER`] for a manual scoped rebuild.
    fn lease_scoped(&self, commit: &Commit) -> Result<Option<(TreeId, PathBuf)>> {
        self.lease_keeping(super::SCOPED_HOLDER, commit, 0)
    }

    fn release(&self, tree: &TreeId, built_at: Option<&Commit>) -> Result<()> {
        let call = ReleaseLanding {
            handle: self.remote.link.handle().clone(),
            tree: tree.clone(),
            built: built_at.cloned(),
        };
        self.remote.link.release_landing(&call).map(|_| ())
    }

    fn commits_between(&self, from: &Commit, to: &Commit) -> Result<usize> {
        self.local.commits_between(from, to)
    }
}
