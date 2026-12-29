//! A cloud worker may disappear during a long command, before it releases its ticket.
//! Save its working copy before tests and runs, and its commits after checks and refused
//! landings. The hub pushes each bundle to the same ticket ref that a release uses.
//!
//! Concurrent commands and separate gate processes share a lock and a receipt. The receipt
//! records the last confirmed HEAD and, for edits, a reproducible commit on top of it. A
//! subsequent check of that HEAD must not replace the edits with their parent.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::ids::{Commit, TicketId, TreeId};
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

/// Sends a cloud session's work to the hub.
pub struct CloudSaver {
    pub trees: Trees,
    pub hub: Arc<CloudHub>,
    /// The integration branch, whose remote-tracking ref the bundle's commits start after.
    pub staging: String,
    /// Holds temporary bundles and the last receipt from the hub.
    pub scratch: PathBuf,
}

impl CloudSaver {
    fn save(&self, tree: &TreeId, edits: bool) -> Option<String> {
        let path = self.trees.path(tree)?;
        let ticket = self.hub.ticket_id();
        let config = self.trees.config();
        let base = ignite_core::refname::tracking_ref(&config.remote, &self.staging);
        let branch = config.save_branch(ticket);
        match save_work(&self.hub, &path, &branch, &base, &self.scratch, edits) {
            Ok(HeadSaved::Already(_)) => None,
            Ok(HeadSaved::Sent {
                commit,
                commits,
                saved,
            }) => Some(format!(
                "sent its work ({commits} commits up to {commit}) to {saved}"
            )),
            Err(error) => Some(error),
        }
    }
}

/// Hold this from before reading the checkout until the hub confirms the upload. Otherwise
/// a slow snapshot can overwrite a newer one, or race a release for the temporary Git ref.
pub(crate) fn lock_saves(scratch: &Path, ticket: &TicketId) -> std::io::Result<File> {
    fs::create_dir_all(scratch)?;
    let file = File::options()
        .create(true)
        .read(true)
        .append(true)
        .open(scratch.join(format!("ignite-{ticket}.lock")))?;
    file.lock()?;
    Ok(file)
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
    save_work(hub, path, branch, base, scratch, false)
}

fn save_work(
    hub: &CloudHub,
    path: &Path,
    branch: &str,
    base: &str,
    scratch: &Path,
    edits: bool,
) -> Result<HeadSaved, String> {
    let ticket = hub.ticket_id();
    let _lock = lock_saves(scratch, ticket).map_err(|e| format!("cannot lock saves: {e}"))?;
    let head = ignite_git::refs::head(path).map_err(|e| format!("cannot read HEAD: {e}"))?;
    let commit = if edits {
        let message = format!(
            "wip: {ticket} saved before a cloud command\n\n{}",
            crate::trees::SAVED_TRAILER
        );
        ignite_git::committed::snapshot_with_message(path, &message)
            .map_err(|e| format!("cannot snapshot its edits: {e}"))?
            .commit
    } else {
        head.clone()
    };
    let sent = scratch.join(format!("ignite-{ticket}-sent"));
    let receipt = if commit == head {
        head.to_string()
    } else {
        format!("{head}\n{commit}")
    };
    if fs::read_to_string(&sent)
        .is_ok_and(|last| last == receipt || (!edits && last.lines().next() == Some(head.as_str())))
    {
        return Ok(HeadSaved::Already(commit));
    }
    let file = scratch.join(format!("ignite-{ticket}-{}.bundle", std::process::id()));
    let result = (|| {
        let commits = ignite_git::save::bundle_count(path, &commit, branch, base, &file)
            .map_err(|e| format!("its work was not bundled: {e}"))?;
        if commits == 0 {
            return Ok(HeadSaved::Already(commit));
        }
        if edits
            && !hub
                .holds_own_ticket()
                .map_err(|e| format!("cannot confirm its claim: {e}"))?
        {
            return Err("the session no longer holds this ticket".to_owned());
        }
        if !ignite_git::refs::head(path).is_ok_and(|current| current == head) {
            return Err("HEAD changed while saving its work".to_owned());
        }
        let bytes = fs::read(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        match hub.send_bundle(&bytes) {
            Ok(stored) => {
                let _ = fs::write(&sent, receipt);
                Ok(HeadSaved::Sent {
                    commit,
                    commits,
                    saved: stored.saved,
                })
            }
            Err(BundleFailure::NotSaved(reason) | BundleFailure::Unconfirmed(reason)) => {
                Err(format!("its work was not saved: {reason}"))
            }
        }
    })();
    let _ = fs::remove_file(&file);
    result
}

/// Saves before a test or run, or after a check or unsuccessful landing. A failed save
/// reports the problem without changing the command's outcome.
pub struct SavingVerb {
    pub inner: Box<dyn Verb>,
    pub saver: Arc<CloudSaver>,
}

impl SavingVerb {
    /// Leaves verbs that need no save unchanged.
    pub fn wrap(verb: Box<dyn Verb>, saver: &Arc<CloudSaver>) -> Box<dyn Verb> {
        if matches!(verb.name(), "test" | "run" | "check" | "land") {
            Box::new(SavingVerb {
                inner: verb,
                saver: saver.clone(),
            })
        } else {
            verb
        }
    }

    fn saving(&self, ctx: &Context, run: impl FnOnce() -> Reply) -> Reply {
        let Some(tree) = ctx.tree.as_ref() else {
            return run();
        };
        let save = |edits| {
            if let Some(line) = self.saver.save(tree, edits) {
                eprintln!("ignite: {} {line}", self.saver.hub.ticket_id());
            }
        };
        if matches!(self.name(), "test" | "run") {
            save(true);
            return run();
        }
        let reply = run();
        let landed = self.name() == "land" && reply.exit == Exit::Success;
        if !landed && reply.exit != Exit::Running {
            save(false);
        }
        reply
    }
}

impl Verb for SavingVerb {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        self.saving(ctx, || self.inner.run(ctx, req))
    }

    fn run_streaming(
        &self,
        ctx: &Context,
        req: &Request,
        progress: Option<&mut dyn FnMut(&str) -> bool>,
    ) -> Reply {
        self.saving(ctx, || self.inner.run_streaming(ctx, req, progress))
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
