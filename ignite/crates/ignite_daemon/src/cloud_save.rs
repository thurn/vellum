//! Saving a cloud session's committed work as it goes, not only when it releases its ticket.
//!
//! A container's work reaches the remote only through the hub (see `crate::cloud_trees`), and a
//! container that stalls, crashes or is frozen never releases: the launcher gives its ticket
//! back when it goes silent, and the container's commits died with it. On 2026-12-03 a session
//! that had made three commits and passed most of `ignite check` lost all of them that way. So
//! after each `ignite check`, whatever its result, and after each `ignite land` that did not
//! land, the session's daemon sends the ticket's committed work to the hub as a bundle, which
//! the hub's machine pushes to the ticket's saved-work ref as it does a release's. A later
//! release or landing replaces it as before, and the launcher's give-back names the ref.
//!
//! Only committed work is sent: edits that are not committed stay in the container until a
//! release saves them. A bundle is sent only for a `HEAD` that differs from the last one the hub
//! confirmed, which is kept in a file beside the bundles because each `ignite` command runs a
//! daemon of its own; every bundle counts against the session's quota of saved work.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::traits::Error;

use crate::cloud_hub::{BundleFailure, CloudHub};
use crate::server::{Context, Verb, error_reply};
use crate::trees::Trees;

pub(crate) const REFUSED_FETCH_NEXT: &str = "run ignite release -m \"<note describing the failed fetch>\" to hand off through the hub. \
     A worker needs working remote access to resume";

/// Reports an account refusal before a cloud command can proceed. Release can save work
/// through the hub without fetching from the refused remote.
pub fn refused_fetch_reply(error: &Error, stage: &str) -> Reply {
    let mut reply = error_reply(error);
    reply.text = format!(
        "{}\nat       {stage}\nnext     {REFUSED_FETCH_NEXT}",
        reply.text
    );
    reply
}

/// Sends a cloud session's committed work to the hub.
pub struct CloudSaver {
    pub trees: Trees,
    pub hub: Arc<CloudHub>,
    /// The integration branch, whose remote-tracking ref the bundle's commits start after.
    pub staging: String,
    /// The folder a bundle is written to while it is sent, which also keeps the last commit the
    /// hub confirmed.
    pub scratch: PathBuf,
}

impl CloudSaver {
    /// Sends the committed work of `tree` unless the hub already has its `HEAD`, and returns a
    /// line saying what happened, or `None` when nothing was sent. A failure never fails the
    /// verb that asked: the work is still in the container.
    pub fn save_committed(&self, tree: &TreeId) -> Option<String> {
        let path = self.trees.path(tree)?;
        let ticket = self.hub.ticket_id();
        let config = self.trees.config();
        let base = ignite_core::refname::tracking_ref(&config.remote, &self.staging);
        let branch = config.save_branch(ticket);
        match save_head(&self.hub, &path, &branch, &base, &self.scratch) {
            Ok(HeadSaved::Already(_)) => None,
            Ok(HeadSaved::Sent {
                commit,
                commits,
                saved,
            }) => Some(format!(
                "sent its committed work ({commits} commits up to {commit}) to {saved}"
            )),
            Err(error) => Some(error),
        }
    }
}

/// How [`save_head`] made sure the hub has a checkout's `HEAD`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadSaved {
    /// The hub confirmed this `HEAD` before, or it has no commits the integration branch lacks.
    Already(Commit),
    /// It was sent now: `commits` commits up to `commit`, pushed to the ref `saved`.
    Sent {
        commit: Commit,
        commits: u32,
        saved: String,
    },
}

/// Sends the committed work of the checkout at `path` to the hub as the ticket's saved work on
/// `branch`, the commits after `base`, unless the hub already confirmed its `HEAD`. The last
/// confirmed `HEAD` is kept in a file in `scratch`, where the bundle is written while it is
/// sent. An error says, as a phrase about "its" work, why the work was not saved.
pub fn save_head(
    hub: &CloudHub,
    path: &Path,
    branch: &str,
    base: &str,
    scratch: &Path,
) -> Result<HeadSaved, String> {
    let head = match ignite_git::refs::local_ref(path, "HEAD") {
        Ok(Some(head)) => head,
        Ok(None) => return Err("its HEAD names no commit".to_owned()),
        Err(error) => return Err(format!("its HEAD could not be read: {error}")),
    };
    let sent = scratch.join(format!("ignite-{}-sent", hub.ticket_id()));
    if std::fs::read_to_string(&sent).is_ok_and(|last| last.trim() == head.as_str()) {
        return Ok(HeadSaved::Already(head));
    }
    std::fs::create_dir_all(scratch).map_err(|error| format!("{}: {error}", scratch.display()))?;
    let file = scratch.join(format!(
        "ignite-{}-{}-committed.bundle",
        hub.ticket_id(),
        std::process::id()
    ));
    let bundled = ignite_git::save::bundle_committed(path, branch, base, &file);
    let result = (|| {
        let (saved, commits) = match bundled {
            Ok(Some(bundled)) => bundled,
            Ok(None) => return Ok(HeadSaved::Already(head)),
            Err(error) => return Err(format!("its committed work was not bundled: {error}")),
        };
        let bytes = std::fs::read(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        match hub.send_bundle(&bytes) {
            Ok(stored) => {
                let _ = std::fs::write(&sent, saved.commit.as_str());
                Ok(HeadSaved::Sent {
                    commit: saved.commit,
                    commits,
                    saved: stored.saved,
                })
            }
            Err(BundleFailure::NotSaved(reason) | BundleFailure::Unconfirmed(reason)) => {
                Err(format!("its committed work was not saved: {reason}"))
            }
        }
    })();
    let _ = std::fs::remove_file(&file);
    result
}

/// A verb of a cloud session that saves the session's committed work when it ends: `check`
/// after any result, `land` only when it did not land, since a landing leaves nothing to save.
pub struct SavingVerb {
    pub inner: Box<dyn Verb>,
    pub saver: Arc<CloudSaver>,
}

impl SavingVerb {
    /// Wraps the session's `check` and `land` verbs, and returns any other verb as it is.
    pub fn wrap(verb: Box<dyn Verb>, saver: &Arc<CloudSaver>) -> Box<dyn Verb> {
        if matches!(verb.name(), "check" | "land") {
            Box::new(SavingVerb {
                inner: verb,
                saver: saver.clone(),
            })
        } else {
            verb
        }
    }

    fn after(&self, ctx: &Context, reply: &Reply) {
        let landed = self.inner.name() == "land" && reply.exit == Exit::Success;
        if landed || reply.exit == Exit::Running {
            return;
        }
        let Some(tree) = ctx.tree.as_ref() else {
            return;
        };
        if let Some(line) = self.saver.save_committed(tree) {
            eprintln!("ignite: {} {line}", self.saver.hub.ticket_id());
        }
    }
}

impl Verb for SavingVerb {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let reply = self.inner.run(ctx, req);
        self.after(ctx, &reply);
        reply
    }

    fn run_streaming(
        &self,
        ctx: &Context,
        req: &Request,
        progress: Option<&mut dyn FnMut(&str) -> bool>,
    ) -> Reply {
        let reply = self.inner.run_streaming(ctx, req, progress);
        self.after(ctx, &reply);
        reply
    }

    fn keeps_its_own_wait(&self) -> bool {
        self.inner.keeps_its_own_wait()
    }

    fn needs_the_tree_lease(&self) -> bool {
        self.inner.needs_the_tree_lease()
    }

    fn blocks_update(&self) -> bool {
        self.inner.blocks_update()
    }

    fn holds_the_tree(&self) -> bool {
        self.inner.holds_the_tree()
    }

    fn waits_for_a_held_tree(&self) -> bool {
        self.inner.waits_for_a_held_tree()
    }
}
