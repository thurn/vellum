//! What the self-update shows in `ignite status` and waits for in `ignite wait
//! deploy-<commit>` (see [`crate::deploy`]): [`SelfUpdate`]'s [`DeployState`].

use std::path::PathBuf;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use ignite_core::ids::Commit;
use ignite_core::traits::Result;

use super::checkout::SettingsChange;
use super::{POLL_EVERY_ROUNDS, ROUND_S, SelfUpdate};
use crate::deploy::{Checked, DeployState, LocalRelease, Work};
use crate::update::{ExecutableStore, Plan, SOURCE, UpdateCheck};

impl DeployState for SelfUpdate {
    fn local(&self) -> LocalRelease {
        let building = self
            .building()
            .as_ref()
            .map(|b| (b.commit.clone(), b.testing.load(Ordering::SeqCst)));
        let work = match building {
            Some((commit, true)) => Some(Work::SelfTesting(commit)),
            Some((commit, false)) => Some(Work::Building(commit)),
            None => match self
                .ready()
                .as_deref()
                .and_then(ExecutableStore::version_of)
            {
                Some(commit) => {
                    let window = self.window();
                    if let Some((round, until)) = window
                        .train_wait()
                        .filter(|(_, until)| *until > self.clock.now())
                    {
                        Some(Work::Deferred {
                            commit,
                            round,
                            until,
                        })
                    } else {
                        Some(Work::Restarting {
                            commit,
                            due: window.due_at(),
                            cap: window.cap_at(),
                        })
                    }
                }
                None => self
                    .failed()
                    .clone()
                    .map(|(commit, reason)| Work::Failed(commit, reason)),
            },
        };
        // The call of `poll_release` that finds a multiple of `POLL_EVERY_ROUNDS` checks the
        // branch, one round of the sender loop after another.
        let rounds = self.rounds.load(Ordering::Relaxed);
        let left = (POLL_EVERY_ROUNDS - rounds % POLL_EVERY_ROUNDS) % POLL_EVERY_ROUNDS;
        LocalRelease {
            own: self.version(),
            branch: self.master.clone(),
            next_check: Some(self.clock.now().plus_seconds(f64::from(left) * ROUND_S)),
            work,
        }
    }

    fn check(&self) -> Result<(Commit, Checked)> {
        let tip = self.git.tip(&self.master)?;
        let Some(own) = self.version() else {
            return Ok((tip, Checked::Current));
        };
        Ok(match self.updater().plan(&own)? {
            Plan::Build(tip) => (tip, Checked::Build),
            Plan::Done(UpdateCheck::Ahead { tip }) => (tip, Checked::Ahead),
            Plan::Done(UpdateCheck::NotNeeded { tip }) => match self.settings_change(&tip) {
                SettingsChange::Changed => (tip, Checked::Build),
                SettingsChange::Unchanged | SettingsChange::Invalid(_) => (tip, Checked::Unchanged),
            },
            Plan::Done(UpdateCheck::Rejected { tip }) => (tip, Checked::Rejected),
            Plan::Done(UpdateCheck::UpToDate | UpdateCheck::Ready { .. }) => {
                (tip, Checked::Current)
            }
        })
    }

    /// The next call of [`SelfUpdate::poll_release`], within a round of the sender loop, checks
    /// the branch.
    fn check_soon(&self) {
        self.rounds.store(0, Ordering::Relaxed);
    }

    /// A version that holds the target's changes to Ignite's source as other commits, as the
    /// daemon still running a hand-pushed commit does once the release is its rebased copy,
    /// runs the release too.
    fn reached(&self, version: &Commit, target: &Commit) -> bool {
        self.contains_source(version, target)
    }

    fn rejection(&self, commit: &Commit) -> Option<String> {
        if !self.store.is_rejected(commit) {
            return None;
        }
        Some(
            self.store
                .rejection(commit)
                .unwrap_or_else(|| format!("{commit} is listed in bin/rejected")),
        )
    }
}

impl SelfUpdate {
    /// A repair can reach the release ref before its rebased copy lands. Use the same
    /// source comparison as the updater. Keep a few successful proofs so a lagging hub
    /// does not cause a history walk on each heartbeat. A missing object can arrive later.
    fn contains_source(&self, version: &Commit, target: &Commit) -> bool {
        if version == target || self.git.is_ancestor(target, version).unwrap_or(false) {
            return true;
        }
        self.equivalent_source(version, target)
    }

    fn equivalent_source(&self, version: &Commit, target: &Commit) -> bool {
        let pair = (version.clone(), target.clone());
        let proofs = || {
            self.source_proofs
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        if proofs().contains(&pair) {
            return true;
        }
        if !self
            .git
            .holds_changes(version, target, SOURCE)
            .unwrap_or(false)
        {
            return false;
        }
        let mut recent = proofs();
        recent.push_front(pair);
        recent.truncate(8);
        true
    }

    /// A real advance by the hub or a rollback of the branch takes precedence even
    /// when the two commits happen to have identical source trees.
    fn supersedes(&self, later: &Commit, earlier: &Commit) -> bool {
        self.git.is_ancestor(earlier, later).unwrap_or(false)
            || (!self.git.is_ancestor(later, earlier).unwrap_or(true)
                && self.equivalent_source(later, earlier))
    }

    /// When the hub is silent or reports our own version, a previous build can
    /// still be ready after the branch moved back. Check the local tracking ref
    /// without adding a remote fetch to the ordinary heartbeat.
    pub(super) fn current_ready(&self, own: &Commit) -> Option<PathBuf> {
        let ready = self.ready().clone()?;
        let target = ExecutableStore::version_of(&ready)?;
        if self.store.is_rejected(&target) {
            return None;
        }
        let release = self.git.known_tip(&self.master).ok()?;
        (target == release || (release != *own && self.supersedes(&release, &target)))
            .then_some(ready)
    }

    /// Follow only a ready or running version that contains the hub's changes and
    /// belongs to the current release history. Re-read the branch for each decision.
    pub(super) fn hub_executable(&self, own: &Commit, hub: &Commit) -> Result<Option<PathBuf>> {
        let release = self.git.tip(&self.master)?;
        if hub == &release {
            // An operator can move the branch back while a later build is ready.
            // Otherwise collect_build would immediately prepare that stale build again.
            self.window().saw(hub, self.clock.now());
        } else {
            let current = |version: &Commit| {
                (version == &release || self.supersedes(&release, version))
                    && self.supersedes(version, hub)
            };
            let ready = self.ready().clone();
            if let Some(version) = ready.as_deref().and_then(ExecutableStore::version_of)
                && &version != hub
                && !self.store.is_rejected(&version)
                && current(&version)
            {
                return Ok(ready);
            }
            if current(own) {
                return Ok(None);
            }
        }
        if !self.check_release_config(hub) {
            return Ok(None);
        }
        Ok(self.stage(hub))
    }
}
