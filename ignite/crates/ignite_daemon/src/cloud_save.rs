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
use ignite_core::traits::{ACCESS_REFUSED, Error};

use crate::cloud_hub::{BundleFailure, CloudHub};
use crate::server::{Context, Verb, error_reply};
use crate::trees::Trees;

pub(crate) const REFUSED_FETCH_NEXT: &str = "run ignite release -m \"<note describing the failed fetch>\" to hand off through the hub. \
     A worker needs working remote access to resume";

/// Reports an account refusal before a cloud command can proceed. Release can save work
/// through the hub without fetching from the refused remote.
pub fn refused_fetch_reply(error: &Error, stage: &str) -> Reply {
    if !error.access_refused() {
        return error_reply(error);
    }
    Reply::text(
        Exit::Unreachable,
        format!(
            "offline  {}\nnext     {REFUSED_FETCH_NEXT}",
            refused_fetch_at(stage)
        ),
    )
}

/// The diagnostic excludes Git's error text, which can contain private remote URLs.
pub(crate) fn refused_fetch_at(stage: &str) -> String {
    format!("{ACCESS_REFUSED} while {stage}")
}

/// Records the head confirmed by the hub in the failed command's reply.
pub fn report_saved_head(reply: &mut Reply, result: Result<HeadSaved, String>) {
    use std::fmt::Write as _;
    match result {
        Ok(HeadSaved::Sent { commit, .. } | HeadSaved::Already { saved: commit, .. }) => {
            let _ = write!(reply.text, "\nsaved    {commit} through the hub");
        }
        Ok(HeadSaved::OnBase(_)) => {}
        Err(_) => reply
            .text
            .push_str("\nkept     the hub did not confirm a save, and work stays in this checkout"),
    }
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
    fn save(&self, tree: &TreeId, edits: bool) -> Option<Result<HeadSaved, String>> {
        let path = self.trees.path(tree)?;
        let ticket = self.hub.ticket_id();
        let config = self.trees.config();
        let base = ignite_core::refname::tracking_ref(&config.remote, &self.staging);
        let branch = config.save_branch(ticket);
        Some(save_work(
            &self.hub,
            &path,
            &branch,
            &base,
            &self.scratch,
            edits,
        ))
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
    /// The hub already confirmed this commit, which can be a snapshot on top of `HEAD`.
    Already { head: Commit, saved: Commit },
    /// The integration branch already holds this commit, so there was no bundle to send.
    OnBase(Commit),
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
    let sent = receipt_path(scratch, ticket);
    let receipt = if commit == head {
        head.to_string()
    } else {
        format!("{head}\n{commit}")
    };
    if let Ok(last) = fs::read_to_string(&sent) {
        if last == receipt {
            return Ok(HeadSaved::Already {
                head,
                saved: commit,
            });
        }
        if !edits
            && last.lines().next() == Some(head.as_str())
            && let Some(saved) = last.lines().nth(1).and_then(|line| Commit::new(line).ok())
        {
            return Ok(HeadSaved::Already { head, saved });
        }
    }
    let file = scratch.join(format!("ignite-{ticket}-{}.bundle", std::process::id()));
    let result = (|| {
        let commits = ignite_git::save::bundle_count(path, &commit, branch, base, &file)
            .map_err(|e| format!("its work was not bundled: {e}"))?;
        if commits == 0 {
            return Ok(HeadSaved::OnBase(commit));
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
        // A new upload can replace the saved ref even when its reply is lost.
        let _ = fs::remove_file(&sent);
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

/// The receipt shared by failed commands and release, under the ticket's save lock.
pub(crate) fn receipt_path(scratch: &Path, ticket: &TicketId) -> PathBuf {
    scratch.join(format!("ignite-{ticket}-sent"))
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
        let save = |edits| self.saver.save(tree, edits);
        let log = |result| {
            let line = match result {
                Ok(HeadSaved::Already { .. } | HeadSaved::OnBase(_)) => return,
                Ok(HeadSaved::Sent {
                    commit,
                    commits,
                    saved,
                }) => {
                    format!("sent its work ({commits} commits up to {commit}) to {saved}")
                }
                Err(error) => error,
            };
            eprintln!("ignite: {} {line}", self.saver.hub.ticket_id());
        };
        if matches!(self.name(), "test" | "run") {
            if let Some(saved) = save(true) {
                log(saved);
            }
            return run();
        }
        let mut reply = run();
        let landed = self.name() == "land" && reply.exit == Exit::Success;
        if !landed
            && reply.exit != Exit::Running
            && let Some(saved) = save(false)
        {
            if reply.exit == Exit::Unreachable
                && reply
                    .text
                    .strip_prefix("offline  ")
                    .is_some_and(|text| text.starts_with(ACCESS_REFUSED))
            {
                report_saved_head(&mut reply, saved);
            } else {
                log(saved);
            }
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
