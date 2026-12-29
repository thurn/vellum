//! The order in which one class's waiting requests are served, and how cores are divided among
//! the requests that start together.
//!
//! On 2026-11-20 sixteen to eighteen agent requests waited for jarvis's 15 cores for hours. The
//! scheduler served them in arrival order and shared the free cores evenly, and every build of
//! a class shrank to the class's even share, so each command ran on about one core and took many
//! times its unloaded time. A one-card change's `ignite check` ran 80 minutes without finishing:
//! its one-core listing steps waited behind ten-core builds, and its builds then ran on one
//! core. So within a class:
//!
//! - The smallest request goes first: a listing step that wants one core is not held up by a
//!   build that wants ten. A request that has waited [`AGED_SECONDS`] goes ahead of every request
//!   that has not, in arrival order, so a stream of small requests cannot hold a large one back
//!   for ever.
//! - Each request in that order gets all it asked for before the next gets anything
//!   ([`Ledger::fill`]), so the first commands finish at full speed instead of all finishing late.
//! - A shrinking grant gives cores back to its own class only for a request that is small
//!   ([`SMALL_CORES`]) or has waited [`AGED_SECONDS`] ([`Ledger::ranks_ahead_of_grants`]). A
//!   large request that arrived later waits for the build, which runs at full speed, instead of
//!   making every build of the class shrink to one core.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

use ignite_core::ids::TicketId;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use ignite_core::traits::Reserve;

use super::super::{Grant, GrantRequest, Urgency};
use super::{Held, Ledger, PAST_POOL_SECONDS, RECLAIM_SECONDS, Waiter};

/// How long a request waits before it goes ahead of every request of its class that has waited
/// less, and before a shrinking grant of its class gives cores back for it whatever its size.
/// Two minutes is the longest wait for cores that a short change should see under full load.
pub const AGED_SECONDS: f64 = 120.0;

/// A request for at most this many cores is small: a listing step, a formatter or a test run of
/// one crate, which ends within seconds to a minute. Shrinking grants of its class give cores
/// back for it at once.
pub const SMALL_CORES: u32 = 2;

impl Ledger {
    /// The waiters of `class` in the order they are served at `now`:
    /// priority requests first, then those that have waited [`AGED_SECONDS`] in arrival order.
    /// The rest go by the cores they want, fewest first, then by arrival order.
    pub(super) fn served_order(&self, class: Class, now: Timestamp) -> Vec<&Waiter> {
        let mut waiters: Vec<&Waiter> = self
            .waiting
            .iter()
            .filter(|w| rank(&w.request) == class)
            .collect();
        // Stable, so equal keys keep the queue's order (see `Ledger::enqueue`).
        waiters.sort_by(|a, b| self.serve_before(a, b, now));
        waiters
    }

    /// Gives one shared core each to the tip round's requests (`Reserve::TipRound`) that found
    /// none of the reserve free, before any class is served. Leaves a core for the first landing
    /// while no landing holds one, and starts nothing while the machine is `pressed` for memory.
    /// A request that finds no shared core either may start past them
    /// ([`Ledger::round_starts_past_pool`]).
    /// Returns the grants, and whether a request that could run is
    /// left without a core, for which lower classes' shrinking grants give theirs back.
    pub(super) fn start_round(
        &mut self,
        free: &mut u32,
        from_reserve: &BTreeMap<u64, u32>,
        pressed: bool,
        now: Timestamp,
    ) -> (Vec<Grant>, bool) {
        let mut waiters = self.served_order(Class::Tip, now);
        waiters.retain(|w| {
            w.request.reserve == Some(Reserve::TipRound) && !from_reserve.contains_key(&w.id)
        });
        if waiters.is_empty() || pressed {
            return (Vec::new(), false);
        }
        let landing = self.guarantees_a_core(Class::Land)
            && self.waiting.iter().any(|w| rank(&w.request) == Class::Land);
        let room = free.saturating_sub(u32::from(landing));
        // The `tip` class reports why the ones left behind wait.
        let (picked, left, _) = self.pick(
            Class::Tip,
            waiters,
            room,
            None,
            from_reserve,
            &mut Vec::new(),
        );
        let mut grants: Vec<Grant> = picked
            .into_iter()
            .map(|id| {
                *free -= 1;
                let waiter = self.waiting.remove(super::index_of(&self.waiting, id));
                self.hold(waiter, 1, 0, 0, now)
            })
            .collect();
        let mut waits = false;
        for id in left {
            let index = super::index_of(&self.waiting, id);
            let waiter = &self.waiting[index];
            // An earlier start in this step may have taken the memory or resource it needs.
            if self.non_core_blocker(waiter, &BTreeSet::new(), 0).is_some() {
                continue;
            }
            if !self.round_starts_past_pool(waiter, now) {
                waits = true;
                continue;
            }
            let waiter = self.waiting.remove(index);
            grants.push(self.hold_past_pool(waiter, now));
        }
        (grants, waits)
    }

    /// Whether `waiter`, a check of a tip round, has waited long enough to start on one core
    /// that the shared cores do not count, and the CPU has an idle core for it. The first grants
    /// of this kind, one for every four shared cores and at least one, need one idle core. As many
    /// again start only while two are idle, which leaves one for a landing's own such start
    /// ([`Ledger::starts_past_pool`]). The two kinds are counted apart, so a round never takes a
    /// landing's place.
    ///
    /// On December 27, 2026 cygnus's rounds had waited 652 minutes for cores in 24 hours, while
    /// grants held all 8 of its shared cores. Its commands used 9.2 of its 16 cores on average
    /// during those waits. With only the first grants allowed, 31 of its rounds' short commands
    /// still waited 105 seconds each on average in the day to 2:45 PM Pacific on December 29.
    ///
    /// A command that wants one core, or uses what it grows to
    /// ([`GrantRequest::grows`]), waits [`PAST_POOL_SECONDS`]. Any other keeps the thread count
    /// it starts with, so it waits [`RECLAIM_SECONDS`] for the reserve, which could start it on
    /// more than one core.
    fn round_starts_past_pool(&self, waiter: &Waiter, now: Timestamp) -> bool {
        let wait = if waiter.request.grows || self.want_of(waiter) == 1 {
            PAST_POOL_SECONDS
        } else {
            RECLAIM_SECONDS
        };
        let held = self.past_pool(Class::Tip);
        let first = self.most_past_pool();
        // Every start in this step has taken its cores off this count already.
        let idle_needed = if held < first { 1 } else { 2 };
        now.seconds_since(waiter.since) >= wait
            && held < 2 * first
            && self.idle_for_land >= idle_needed
    }

    fn serve_before(&self, a: &Waiter, b: &Waiter, now: Timestamp) -> Ordering {
        let aged = |w: &Waiter| aged(w, now);
        let tip_build = |w: &Waiter| w.request.reserve == Some(Reserve::TipBuild);
        if tip_build(a) != tip_build(b) {
            return tip_build(b).cmp(&tip_build(a));
        }
        // `None` sorts before `Some`, so an urgent request is compared as the lower key.
        let urgency = |w: &Waiter| w.request.urgency.map_or(u8::MAX, |u| u as u8);
        if urgency(a) != urgency(b) {
            return urgency(a).cmp(&urgency(b));
        }
        let priority = |w: &Waiter| w.request.priority_ticket.is_some();
        if priority(a) != priority(b) {
            return priority(b).cmp(&priority(a));
        }
        // Only the audit budget can make one of these requests. A repair or priority
        // request still starts first. Ordinary work cannot starve the reserved second.
        let audit = |w: &Waiter| w.request.reserve == Some(Reserve::Audit);
        if audit(a) != audit(b) {
            return audit(b).cmp(&audit(a));
        }
        match (aged(a), aged(b)) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => a.since.cmp(&b.since),
            (false, false) => self
                .want_of(a)
                .cmp(&self.want_of(b))
                .then(a.since.cmp(&b.since)),
        }
    }

    /// Restores the ticket whose priority, and the urgency, an adopted grant used.
    pub(in crate::sched) fn record_priority(
        &mut self,
        id: u64,
        ticket: Option<TicketId>,
        urgency: Option<Urgency>,
    ) {
        if let Some(held) = self.held.get_mut(&id) {
            held.priority_ticket = ticket;
            held.urgency = urgency;
        }
    }

    /// Whether `waiter` is one a shrinking grant of its own class gives cores back for: it is
    /// urgent ([`Urgency`](super::super::Urgency)), small ([`SMALL_CORES`]) or has waited
    /// [`AGED_SECONDS`].
    pub(super) fn ranks_ahead_of_grants(&self, waiter: &Waiter, now: Timestamp) -> bool {
        waiter.request.urgency.is_some() || self.want_of(waiter) <= SMALL_CORES || aged(waiter, now)
    }

    /// The cores `waiter` would take with nothing else waiting.
    pub(super) fn want_of(&self, waiter: &Waiter) -> u32 {
        self.most_of(waiter)
            .min(self.room_beside(&waiter.request).unwrap_or(u32::MAX).max(1))
    }

    /// The cores `waiter` asked for, capped at what one command may hold.
    pub(super) fn most_of(&self, waiter: &Waiter) -> u32 {
        waiter
            .request
            .cores
            .clamp(1, self.limits.max_for(&waiter.request))
    }

    pub(super) fn record_core_waits(&mut self, waiting_for_cores: &BTreeSet<u64>, now: Timestamp) {
        for waiter in &mut self.waiting {
            if waiting_for_cores.contains(&waiter.id) {
                waiter.core_wait_since.get_or_insert(now);
            } else {
                waiter.core_wait_since = None;
            }
        }
    }

    /// Whether any command waits for cores now.
    pub fn cores_wanted(&self) -> bool {
        self.waiting.iter().any(|w| w.core_wait_since.is_some())
    }

    /// The longest uninterrupted wait for cores in these classes, in seconds.
    pub fn longest_core_wait(&self, classes: &[Class], now: Timestamp) -> f64 {
        self.waiting
            .iter()
            .filter(|w| classes.contains(&w.request.class))
            .filter_map(|w| w.core_wait_since)
            .map(|since| now.seconds_since(since).max(0.0))
            .fold(0.0, f64::max)
    }
}

/// The class a request is scheduled in: its own, except that a tip round's build check
/// (`Reserve::TipBuild`) is scheduled in `land`, the highest, and goes first within it, and an
/// emergency's or a rush's command ([`Urgency`](super::super::Urgency)) is scheduled in `land`
/// right behind it.
///
/// On 2026-11-20 tip rounds on one machine took 35 to 90 minutes, most of it building, while up
/// to 15 agent sessions held the machine's cores. A tip build took its reserve at once but waited
/// in `tip`, below `agent`, for the rest of what it asked for, so each round tested a tip that
/// predated the fixes for the failures the round before had reported, and `master` stood still
/// for 11 hours. A tip build says whether the `staging` tip, where every new ticket starts, compiles, so it now
/// takes free cores before landings and agents do, makes their shrinking grants give cores back,
/// and gives none back itself ([`Held::rank`]). It is still reported in `tip`.
///
/// The operator starts a rush with `/rush` when one session's work must finish first. Its
/// commands, and those of an incident or justiciar ticket, take free cores before landings and
/// agents do, make the shrinking grants of every class give cores back, and give none back
/// themselves, as a tip build does.
pub(super) fn rank(request: &GrantRequest) -> Class {
    if matches!(request.reserve, Some(Reserve::TipBuild | Reserve::Audit))
        || request.urgency.is_some()
    {
        Class::Land
    } else {
        request.class
    }
}

impl Held {
    /// The class this grant is scheduled in ([`rank`]).
    pub(super) fn rank(&self) -> Class {
        if matches!(self.reserve, Some(Reserve::TipBuild | Reserve::Audit))
            || self.urgency.is_some()
        {
            Class::Land
        } else {
            self.class
        }
    }
}

fn aged(waiter: &Waiter, now: Timestamp) -> bool {
    now.seconds_since(waiter.since) >= AGED_SECONDS
}

/// Shares `cores` among claims that want `wants` each, evenly. A claim that wants less than an
/// even share gets what it wants, and the rest is shared among the others; cores that do not
/// divide evenly go to the earliest claims. A claim may get none when there are more claims
/// than cores. Growing grants of one class share free cores this way.
pub(super) fn share(wants: &[u32], cores: u32) -> Vec<u32> {
    let mut grants = vec![0; wants.len()];
    let mut open: Vec<usize> = (0..wants.len()).collect();
    let mut left = cores;
    while !open.is_empty() {
        let even = left / open.len() as u32;
        let (settled, rest): (Vec<usize>, Vec<usize>) =
            open.iter().partition(|&&i| wants[i] <= even);
        if settled.is_empty() {
            let extra = (left % open.len() as u32) as usize;
            for (n, &i) in open.iter().enumerate() {
                grants[i] = even + u32::from(n < extra);
            }
            break;
        }
        for i in settled {
            grants[i] = wants[i];
            left -= wants[i];
        }
        open = rest;
    }
    grants
}
