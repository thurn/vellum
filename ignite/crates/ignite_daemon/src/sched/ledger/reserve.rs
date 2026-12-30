//! The tip reserve: cores kept for the work of a tip round before `master` moves, first of all
//! its build checks, which say whether the `staging` tip that every new ticket starts from
//! compiles.
//!
//! On 2026-11-19 on one machine, 8,053 of 9,692 commands started on one core, and every command
//! of the slowest landing ran on one core, because a higher class does not take cores from the
//! running grants of a lower one. So the machine keeps `tip_build_cores` out of the cores it
//! shares ([`super::Limits::tip_build`]), the way it keeps the express lane's cores:
//!
//! - A request with `Reserve::TipBuild` takes up to all of the reserve that no other such grant
//!   holds and starts at once, whatever the shared cores and the load outside Ignite. It takes
//!   the rest of what it wants from the shared cores ahead of every class, at once or, with a
//!   cores file, by growing (see `rank` in `ledger/order.rs`). Several such requests share the
//!   reserve in the order they were first asked for.
//! - A request with `Reserve::TipRound`, one of the round's other builds and checks before
//!   `master` moves or a run of a culprit search or revert, which the tip loop waits for, takes up to all of the reserve that no `Reserve::TipBuild` request takes or
//!   holds, and starts at once on it. It takes the rest of what it wants from the shared cores
//!   in its own class, `tip`, below agents. On 2026-11-25 one machine kept 2 cores for build
//!   checks only, and its other tip commands waited up to 1,500 s for cores behind agent work,
//!   so its tip rounds took 12 to 150 minutes and `master` stood still for hours.
//! - A `Reserve::TipRound` request that finds no core of the reserve free takes the next free
//!   shared core, ahead of every class ([`Ledger::start_round`]). It gets one core that way, and
//!   grows in its own class. While no landing holds a core, one is left for the first landing.
//!   Before, such a request waited in `tip`, below agents: on December 23, 2026 one machine's
//!   round for release train 33 ran one command at a time for an hour beside agents' builds, and
//!   a check that takes 82 seconds waited 1,022 for its cores.
//! - An overdue platform sweep (`Reserve::Sweep`) starts on one core that the round's requests
//!   leave, and grows into idle ones like any command on the reserve. The round's next request
//!   takes back all but the first. It verifies a `master` that has already moved, so the round,
//!   which `master` waits for, goes first. Sweeps used to ask as the round's own commands did,
//!   for up to four of six cores, and kept them for as long as a command ran.
//! - A command on the reserve that started with fewer cores than it asked for grows into reserve
//!   cores that come free, once every waiting request on the reserve has its part
//!   ([`Ledger::grow_on_reserve`]). The next request on the reserve takes them back at once
//!   ([`Ledger::recall_reserve_growth`]). Before, a running command grew only into shared
//!   cores. On December 23, 2026 the listing of release train 33's `oracle` checks asked for
//!   four cores and got the last free one of jarvis's six. It ran on that one core for 943
//!   seconds, though two to four others of the reserve were idle for the last ten minutes, and
//!   it held up the round's other builds. The same listing took 167 seconds in the round before.
//! - A shared resource that a waiting request of a tip round wants goes to that request
//!   before any other request of any class ([`Ledger::kept_for_tip`]).
//!   Classes are served in order, so without this a `tip` check waited behind every `land` and
//!   `agent` request for the same resource, including ones asked for after it. On 2026-11-26
//!   jarvis was the only Mac with a calibrated count guest, and its tip round's `counts` and
//!   `client-frame-counts` checks waited 120 to 763 s for the `bench-vm` resource while landings
//!   and agents' checks of the same families took turns holding it for about five minutes each.
//! - Express runs and release builds can borrow idle tip cores. Landings and agents can borrow
//!   from either reserve while its owner has no work. Neither kind of loan delays the reserve
//!   owner.
//! - The reserve's cores come back when the grant is released, also for a grant a restarted
//!   daemon adopted ([`Ledger::adopt_reserved`]).

use std::collections::BTreeMap;

use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::Reserve;

use super::super::measured::GrantUse;
use super::super::{Grant, GrantRequest};
use super::order::share;
use super::runs::RunAge;
use super::{Held, Ledger, Origin, Waiter, gives_back};

/// The order in which the requests on the tip reserve get its cores.
const SERVED: [Reserve; 3] = [Reserve::TipBuild, Reserve::TipRound, Reserve::Sweep];

impl Ledger {
    /// How many units of the resource `name` that `waiter` must leave free for other requests
    /// still waiting for `name`, other than those already `picked` in this step. Requests of a
    /// tip round leave none, so they share the resource in their usual order. Every other
    /// request leaves one for each of theirs. A scheduled sweep (`Reserve::Sweep`) and the
    /// commands of landings and agents take the resource in the order they asked for it. On
    /// December 24, 2026 an agent's check waited for a shared core and `bench-vm`, a sweep that
    /// asked four seconds later started at once on the reserve, and the check waited 58 minutes. A
    /// running grant is never stopped for this: the tip request waits at most for the current
    /// holders to finish.
    ///
    /// A tip request that cannot start even with `name` free does not keep it
    /// ([`Self::could_take`]), so a landing's check runs on the idle resource meanwhile.
    pub(super) fn kept_for_tip(&self, name: &str, waiter: &Waiter, picked: &[u64]) -> u32 {
        let sweeps = |w: &Waiter| w.request.reserve == Some(Reserve::Sweep);
        let round = |w: &Waiter| w.request.reserve.is_some_and(Reserve::is_tip) && !sweeps(w);
        if round(waiter) {
            return 0;
        }
        let kept = self.waiting.iter().filter(|w| {
            let first = if sweeps(waiter) {
                matches!(w.request.class, Class::Land | Class::Agent) && w.since <= waiter.since
            } else {
                sweeps(w) && w.since < waiter.since
            };
            (round(w) || first)
                && w.id != waiter.id
                && !picked.contains(&w.id)
                && w.request.resources.iter().any(|r| r == name)
                && self.could_take(name, w)
        });
        u32::try_from(kept.count()).unwrap_or(u32::MAX)
    }

    /// Whether tip request `waiter` could start if the resource `name` were free: it has the
    /// memory and every other resource it needs, and a sweep also has a core. While one of these
    /// is missing, keeping `name` for it leaves `name` unused for as long as other commands run.
    /// The request keeps its place in `waiting`, so it is ahead again once it could start.
    ///
    /// A check of the round keeps `name` while it waits for a core, because it gets the next
    /// free one ([`Ledger::start_round`]) and `master` waits for it. So do landings and agents
    /// that a sweep waits behind: a sweep may hold the resource for an hour.
    fn could_take(&self, name: &str, waiter: &Waiter) -> bool {
        if waiter.request.reserve.is_none() {
            return true;
        }
        let others_free = waiter
            .request
            .resources
            .iter()
            .filter(|other| *other != name)
            .all(|other| self.resource_held(other) < self.limits.capacity(other));
        let has_core = waiter.request.reserve != Some(Reserve::Sweep)
            || self.tip_reserve_free() > 0
            || self.outside_cores() + self.committed_cores() < self.limits.cores;
        others_free && has_core && self.memory_blocker(waiter).is_none()
    }

    /// The cores of the tip reserve each waiting request on it would take if it started now:
    /// what it wants, from what no grant holds, `Reserve::TipBuild` requests before
    /// `Reserve::TipRound` ones, then one core for each `Reserve::Sweep` one, each kind in the
    /// order the requests were first asked for. A request whose required resources are occupied,
    /// or that needs more memory than is free, cannot start in this step, so runnable tip work
    /// behind it may use idle tip reserve cores meanwhile while the blocked request keeps
    /// its place and resource precedence in `waiting` ([`Ledger::kept_for_tip`]). None while the
    /// machine is `pressed` for memory, when nothing new starts.
    fn reserve_parts(&self, pressed: bool) -> BTreeMap<u64, u32> {
        self.reserve_parts_of(if pressed { 0 } else { self.tip_reserve_free() })
    }

    /// [`Self::reserve_parts`] if `free` cores of the reserve were free.
    fn reserve_parts_of(&self, mut free: u32) -> BTreeMap<u64, u32> {
        let mut parts = BTreeMap::new();
        let mut claimed: BTreeMap<&str, u32> = BTreeMap::new();
        let mut started = Vec::new();
        let memory = self.unclaimed_memory_mb();
        for reserve in SERVED {
            for waiter in &self.waiting {
                if free == 0 {
                    return parts;
                }
                if waiter.request.reserve != Some(reserve) {
                    continue;
                }
                if !self.held.is_empty() && waiter.request.memory_mb > memory && memory.is_some() {
                    continue;
                }
                if waiter.request.resources.iter().any(|name| {
                    let held = self.resource_held(name);
                    let ahead = claimed.get(name.as_str()).copied().unwrap_or(0);
                    let ahead = ahead + self.kept_for_tip(name, waiter, &started);
                    held + ahead >= self.limits.capacity(name)
                }) {
                    continue;
                }
                let want = match reserve {
                    Reserve::Sweep => 1,
                    _ => self.want_of(waiter),
                };
                let part = want.min(free);
                free -= part;
                for name in &waiter.request.resources {
                    *claimed.entry(name.as_str()).or_default() += 1;
                }
                started.push(waiter.id);
                parts.insert(waiter.id, part);
            }
        }
        parts
    }

    /// The cores of the tip reserve that grants on it hold.
    pub(super) fn tip_reserve_used(&self) -> u32 {
        self.held.values().map(|h| h.reserved).sum()
    }

    /// The cores of the tip reserve no grant on it holds. Cores lent to a loan
    /// count as free: the loan only borrows them while they are idle.
    fn tip_reserve_free(&self) -> u32 {
        self.limits
            .tip_build
            .saturating_sub(self.tip_reserve_used())
    }

    /// Divides the reserve for this step: takes back what running commands grew into for the
    /// waiting requests, gives each of those its part ([`Self::reserve_parts`]), and lets
    /// running commands grow into the rest. Adds each command that changed size to `resized`.
    pub(super) fn share_reserve(
        &mut self,
        pressed: bool,
        resized: &mut Vec<(u64, u32)>,
    ) -> BTreeMap<u64, u32> {
        if pressed {
            return self.reserve_parts(pressed);
        }
        resized.extend(self.recall_reserve_growth());
        let parts = self.reserve_parts(pressed);
        resized.extend(self.grow_on_reserve(parts.values().sum()));
        parts
    }

    /// Takes back reserve cores that running commands grew into, newest command first, for the
    /// requests that can start on the reserve now, from platform sweeps before the round's own
    /// commands. Each command keeps the cores it started with.
    /// Returns each command that gave cores back with its new size.
    fn recall_reserve_growth(&mut self) -> Vec<(u64, u32)> {
        let grown: u32 = self.held.values().map(|h| h.reserve_grown).sum();
        if grown == 0 {
            return Vec::new();
        }
        let free = self.tip_reserve_free();
        let wanted: u32 = self.reserve_parts_of(free + grown).values().sum();
        let mut recall = wanted.saturating_sub(free);
        let mut resized = Vec::new();
        for sweeps in [true, false] {
            for (&id, held) in self.held.iter_mut().rev() {
                let back = held.reserve_grown.min(recall);
                if back > 0 && (held.reserve == Some(Reserve::Sweep)) == sweeps {
                    held.cores -= back;
                    held.reserved -= back;
                    held.reserve_grown -= back;
                    recall -= back;
                    resized.push((id, held.cores));
                }
            }
        }
        resized
    }

    /// Shares the reserve cores that are idle, less the `waiting` ones that requests take in
    /// this step, among the running commands on the reserve that hold fewer than they asked
    /// for: `Reserve::TipBuild` ones first, then `Reserve::TipRound` ones, then platform sweeps,
    /// evenly within each.
    /// Returns each command that grew with its new size.
    fn grow_on_reserve(&mut self, waiting: u32) -> Vec<(u64, u32)> {
        let mut free = self
            .tip_reserve_free()
            .saturating_sub(self.express_tip_loans() + waiting);
        let mut resized = Vec::new();
        for reserve in SERVED {
            let (ids, wants): (Vec<u64>, Vec<u32>) = self
                .held
                .iter()
                .filter(|(_, h)| h.reserve == Some(reserve) && !h.stopping)
                .filter_map(|(&id, h)| Some((id, h.grows_to?.saturating_sub(h.cores))))
                .filter(|&(_, missing)| missing > 0)
                .unzip();
            for (id, extra) in ids.into_iter().zip(share(&wants, free)) {
                if extra == 0 {
                    continue;
                }
                let held = self.held.get_mut(&id).expect("a short grant is held");
                held.cores += extra;
                held.reserved += extra;
                held.reserve_grown += extra;
                // A grant that grew counts all its cores until its use at the new size is known.
                held.usage.reset();
                free -= extra;
                resized.push((id, held.cores));
            }
        }
        resized
    }

    /// Records that adopted grant `id` was made from the tip reserve for `reserve`, so it holds
    /// the reserve's cores again, as many as it holds and the reserve has free, until it is
    /// released.
    pub fn adopt_reserved(&mut self, id: u64, reserve: Reserve) {
        let free = self.tip_reserve_free();
        if let Some(held) = self.held.get_mut(&id) {
            held.reserved = if reserve.is_tip() {
                held.cores.min(free)
            } else {
                0
            };
            held.reserve = Some(reserve);
        }
    }

    /// Marks an express run active before scheduling any work, even if it wants no extra cores.
    pub(in crate::sched) fn begin_express(
        &mut self,
        request: Option<GrantRequest>,
        now: Timestamp,
    ) -> u64 {
        let id = match request {
            Some(request) => self.enqueue(request, now),
            None => self.next_id(),
        };
        self.express_runs.insert(id);
        id
    }

    /// Adds idle tip cores to an express run's shared grant. Returns a grant even at zero
    /// extra cores when an express reserve is configured, so the run can release its claim.
    pub(in crate::sched) fn finish_express(&mut self, id: u64, wanted: u32) -> Option<u32> {
        self.waiting.retain(|waiter| waiter.id != id);
        let extra = wanted.min(
            self.tip_reserve_free()
                .saturating_sub(self.express_tip_loans()),
        );
        if let Some(held) = self.held.get_mut(&id) {
            held.cores += extra;
            held.first += extra;
            held.lent += extra;
            return Some(held.cores);
        }
        if extra == 0 && self.limits.express() == 0 {
            self.express_runs.remove(&id);
            return None;
        }
        self.held.insert(
            id,
            Held {
                class: Class::Land,
                cores: extra,
                first: extra,
                resources: Vec::new(),
                memory_mb: None,
                grows_to: None,
                alone_to: None,
                shrinks: false,
                unseen_memory: false,
                stopping: false,
                origin: Origin::Granted,
                usage: GrantUse::default(),
                reserved: 0,
                reserve_grown: 0,
                lent: extra,
                agent_lent: 0,
                past_pool: 0,
                reserve: None,
                priority_ticket: None,
                urgency: None,
                run: None,
                beside: None,
            },
        );
        Some(extra)
    }

    fn express_tip_loans(&self) -> u32 {
        self.held.values().map(|h| h.lent).sum()
    }

    pub(super) fn agent_borrowed(&self) -> u32 {
        self.held.values().map(|h| h.agent_lent).sum()
    }

    pub(super) fn express_active(&self) -> bool {
        !self.express_runs.is_empty()
    }

    /// Treat both idle reserves as one source of loans. A waiting request on the tip reserve
    /// counts even if its memory or resources keep it from starting this step.
    pub(in crate::sched) fn agent_reserve(&self) -> u32 {
        let tip_active = self
            .held
            .values()
            .any(|h| h.reserve.is_some_and(Reserve::is_tip))
            || self
                .waiting
                .iter()
                .any(|w| w.request.reserve.is_some_and(Reserve::is_tip));
        let tip = if tip_active {
            0
        } else {
            self.limits
                .tip_build
                .saturating_sub(self.express_tip_loans())
        };
        let express = if self.express_active() {
            0
        } else {
            self.limits.express()
        };
        tip + express
    }

    /// Space on either reserve that is still unused after charging active grants and any CPU
    /// use outside them. Express runs claim their base cores from their first scheduling step.
    fn reserve_room(&self) -> f64 {
        let held = self.tip_reserve_used() + self.express_tip_loans() + self.agent_borrowed();
        let express = if self.express_active() {
            self.limits.express()
        } else {
            0
        };
        f64::from(self.limits.reserved.saturating_sub(held))
            - self.untracked.max(f64::from(express))
    }

    pub(super) fn outside_cores(&self) -> u32 {
        (self.outside - self.reserve_room().max(0.0)).round() as u32
    }

    pub(super) fn agent_loan_room(&self) -> u32 {
        let idle = (self.reserve_room() - self.outside).round() as u32;
        let excess_shared =
            (self.committed_cores() + self.outside_cores()).saturating_sub(self.limits.cores);
        self.agent_reserve()
            .saturating_sub(self.agent_borrowed())
            .min(idle)
            .saturating_sub(excess_shared)
    }

    /// Reserve owners can start immediately. Shrink borrowers that can return cores and charge
    /// the rest to the shared pool until their commands finish. New loans still have to fit in
    /// any reserve left idle by the owners.
    pub(super) fn recall_agent_loans(&mut self) -> Vec<(u64, u32)> {
        let mut recall = self.agent_borrowed().saturating_sub(self.agent_reserve());
        let mut resized = Vec::new();
        for (&id, held) in self.held.iter_mut().rev() {
            if recall == 0 {
                break;
            }
            if held.grows_to.is_some() {
                let shrink = recall.min(held.agent_lent).min(gives_back(held));
                if shrink > 0 {
                    held.cores -= shrink;
                    held.agent_lent -= shrink;
                    recall -= shrink;
                    resized.push((id, held.cores));
                }
            }
        }
        for held in self.held.values_mut().rev() {
            if recall == 0 {
                break;
            }
            let returned = recall.min(held.agent_lent);
            held.agent_lent -= returned;
            recall -= returned;
        }
        resized
    }

    /// Records the grant with its tip-reserve and borrowed portions.
    pub(super) fn hold(
        &mut self,
        waiter: Waiter,
        cores: u32,
        reserved: u32,
        agent_lent: u32,
        now: Timestamp,
    ) -> Grant {
        let cores = cores + reserved;
        // The scheduler can step several times between samples. Charge new starts,
        // including the tip round served first, against the same idle CPU reading.
        self.idle_for_land = self.idle_for_land.saturating_sub(cores);
        let queued_s = now.seconds_since(waiter.since).max(0.0) as u64;
        // A grant with a cores file grows: its command follows the file through its jobserver,
        // and a command that rereads the file starts more threads.
        let grows_to = waiter.request.cores_file.is_some().then(|| {
            waiter
                .request
                .cores
                .clamp(1, self.limits.max_for(&waiter.request))
        });
        let alone_to = self.limits.alone_to(&waiter.request);
        self.held.insert(
            waiter.id,
            Held {
                class: waiter.request.class,
                cores,
                first: cores,
                resources: waiter.request.resources.clone(),
                memory_mb: waiter.request.memory_mb,
                grows_to,
                alone_to,
                shrinks: waiter.request.shrinks,
                unseen_memory: true,
                stopping: false,
                origin: Origin::Granted,
                usage: GrantUse::default(),
                reserved,
                reserve_grown: 0,
                lent: 0,
                agent_lent,
                past_pool: 0,
                reserve: waiter.request.reserve,
                priority_ticket: waiter.request.priority_ticket.clone(),
                urgency: waiter.request.urgency,
                run: waiter.request.run.then_some(RunAge::Since(now)),
                beside: waiter.request.beside.clone(),
            },
        );
        Grant {
            id: waiter.id,
            cores,
            resources: waiter.request.resources,
            queued_s,
            cores_file: waiter.request.cores_file,
            priority_ticket: waiter.request.priority_ticket,
            urgency: waiter.request.urgency,
        }
    }
}
