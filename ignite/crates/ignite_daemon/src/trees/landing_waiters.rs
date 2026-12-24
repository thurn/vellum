//! The replays that wait for a landing tree, and the tree each running landing freed last.

use ignite_core::ids::Handle;
use ignite_core::time::Timestamp;
use ignite_store::local::rows::Tree;
use ignite_store::local::{handle_stops, handles as handle_store, trees as store};

use super::{Kind, Locked, Trees};

/// How long a replay waiter keeps its claim without polling again before the allocator considers
/// it gone. Replays poll every 15 seconds, so four intervals cover transient daemon pauses
/// without letting a wedged caller block verification indefinitely.
pub(crate) const LANDING_WAITER_TTL_S: f64 = 60.0;

/// A live replay waiting for the next free landing tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LandingWaiter {
    holder: String,
    owner: Option<Handle>,
    last_seen: Timestamp,
}

/// How long a tree that was just freed counts as the one a waiting replay will take: two of the
/// replay's polls. One that is still free after that is kept from being leased by something else,
/// such as a process that runs in it.
const JUST_FREED_S: f64 = 30.0;

/// A landing tree that a verb freed while it still runs. A landing by verdict that gave its tree
/// to another landing gets it back before any other free tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HadTree {
    holder: String,
    owner: String,
    tree: String,
}

impl Trees {
    /// Withdraws a pending replay wait for `(holder, owner)` on stop, timeout or cancellation.
    pub fn cancel_landing_wait(&self, holder: &str, owner: Option<&Handle>) {
        let mut locked = self.lock();
        Self::remove_landing_waiter(&mut locked, holder, owner);
    }

    /// Whether a live replay waits for a landing tree, so that a sweep holding one gives it up
    /// (see [`crate::tip`]), as does a landing that waits for the integration branch's lease.
    ///
    /// Each tree freed in the last [`JUST_FREED_S`] seconds counts for one waiting replay, which
    /// has yet to ask again for it. Otherwise every holder that asks in between would give its
    /// tree up for the same replay.
    pub fn replay_waits(&self) -> bool {
        let mut locked = self.lock();
        self.prune_landing_waiters(&mut locked);
        if locked.landing_waiters.is_empty() {
            return false;
        }
        let root = self.root_in(&locked.db);
        let now = self.inner.clock.now();
        let just_freed = store::all(&locked.db)
            .unwrap_or_default()
            .iter()
            .filter(|row| {
                row.kind == Kind::Landing.as_str()
                    && row.state == store::State::Free.as_str()
                    && self.inner.config.uses(&root, row)
                    && row
                        .last_used
                        .as_deref()
                        .and_then(|at| Timestamp::parse(at).ok())
                        .is_some_and(|at| now.seconds_since(at) < JUST_FREED_S)
            })
            .count();
        locked.landing_waiters.len() > just_freed
    }

    /// Clears all pending replay waits owned by `owner`, such as when its verb finishes or dies.
    pub fn clear_landing_waiters_for_owner(&self, owner: &Handle) {
        let mut locked = self.lock();
        locked
            .landing_waiters
            .retain(|waiter| waiter.owner.as_ref() != Some(owner));
        locked.landing_had.retain(|had| had.owner != owner.as_str());
    }

    fn waiter_alive(&self, locked: &Locked, waiter: &LandingWaiter, now: Timestamp) -> bool {
        if now.seconds_since(waiter.last_seen) > LANDING_WAITER_TTL_S {
            return false;
        }
        let Some(owner) = &waiter.owner else {
            return true;
        };
        if self
            .inner
            .steps
            .by_handle(owner)
            .is_some_and(|activity| activity.stop_requested())
        {
            return false;
        }
        if handle_stops::get(&locked.db, owner.as_str())
            .ok()
            .flatten()
            .is_some_and(|stop| stop.asked)
        {
            return false;
        }
        let Ok(Some(row)) = handle_store::get(&locked.db, owner.as_str()) else {
            return false;
        };
        if row.state != "running" {
            return false;
        }
        if row.pid.is_some()
            && !crate::verbproc::alive(&crate::update::Home::from_env().root, owner)
        {
            return false;
        }
        true
    }

    pub(super) fn prune_landing_waiters(&self, locked: &mut Locked) {
        let now = self.inner.clock.now();
        let waiters = std::mem::take(&mut locked.landing_waiters);
        locked.landing_waiters = waiters
            .into_iter()
            .filter(|waiter| self.waiter_alive(locked, waiter, now))
            .collect();
    }

    pub(super) fn note_landing_waiter(
        &self,
        locked: &mut Locked,
        holder: &str,
        owner: Option<&Handle>,
    ) {
        let now = self.inner.clock.now();
        if let Some(existing) = locked
            .landing_waiters
            .iter_mut()
            .find(|w| w.holder == holder && w.owner.as_ref() == owner)
        {
            existing.last_seen = now;
        } else {
            locked.landing_waiters.push(LandingWaiter {
                holder: holder.to_owned(),
                owner: owner.cloned(),
                last_seen: now,
            });
        }
    }

    pub(super) fn remove_landing_waiter(locked: &mut Locked, holder: &str, owner: Option<&Handle>) {
        locked
            .landing_waiters
            .retain(|w| !(w.holder == holder && w.owner.as_ref() == owner));
    }

    /// The landing tree that the verb `owner` freed last under `holder`.
    pub(super) fn had_landing<'a>(
        locked: &'a Locked,
        holder: &str,
        owner: &Handle,
    ) -> Option<&'a str> {
        let mut had = locked.landing_had.iter();
        had.find(|had| had.owner == owner.as_str() && had.holder == holder)
            .map(|had| had.tree.as_str())
    }

    /// Notes that the holder of the landing tree `row`, as it was leased, freed it.
    pub(super) fn note_had_landing(locked: &mut Locked, row: &Tree) {
        let (Some(holder), Some(owner)) = (&row.ticket, &row.owner) else {
            return;
        };
        locked
            .landing_had
            .retain(|had| had.owner != *owner || had.holder != *holder);
        locked.landing_had.push(HadTree {
            holder: holder.clone(),
            owner: owner.clone(),
            tree: row.id.clone(),
        });
    }
}
