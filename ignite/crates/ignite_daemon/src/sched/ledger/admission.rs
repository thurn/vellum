//! Admission decisions for one class of queued commands.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ignite_core::ids::TreeId;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::super::Grant;
use super::order::share;
use super::{Ledger, PAST_POOL_SECONDS, Step, Waiter};

/// Why a request was left in the queue by this scheduler step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::sched) enum Blocker {
    SharedCores {
        total: u32,
        committed: u32,
        outside: u32,
    },
    EarlierRequests,
    HigherClass(Class),
    ClassFloors,
    Reclaiming,
    /// The same landing's lint checks go first, or its two parts hold all it may hold.
    OwnLint,
    IdlePolicy,
    MemoryPressure,
    Memory {
        need: u64,
        free: u64,
    },
    Resource {
        name: String,
        capacity: u32,
        held: u32,
        ahead: u32,
    },
}

impl Blocker {
    /// The shared resource the request waits for, when that is what holds it back.
    pub(in crate::sched) fn resource(&self) -> Option<&str> {
        match self {
            Self::Resource { name, .. } => Some(name),
            _ => None,
        }
    }
}

impl fmt::Display for Blocker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SharedCores {
                total,
                committed,
                outside,
            } => write!(
                f,
                "shared core pool exhausted ({committed} of {total} cores counted for Ignite grants, {outside} for outside load)"
            ),
            Self::EarlierRequests => f.write_str("earlier requests took the available cores"),
            Self::HigherClass(class) => write!(
                f,
                "shared cores reserved for higher-priority {} work",
                class.as_str()
            ),
            Self::ClassFloors => f.write_str("shared cores reserved for class floors"),
            Self::Reclaiming => f.write_str("lower-priority grants returning cores"),
            Self::OwnLint => {
                f.write_str("the landing's lint checks and listing share one command's cores")
            }
            Self::IdlePolicy => {
                f.write_str("the scheduler is draining or the idle core limit is reached")
            }
            Self::MemoryPressure => f.write_str("machine memory pressure"),
            Self::Memory { need, free } => write!(
                f,
                "memory budget ({free} MiB available, {need} MiB estimated)"
            ),
            Self::Resource {
                name,
                capacity,
                held,
                ahead,
            } => write!(
                f,
                "resource `{name}` at capacity ({held} held, {ahead} set aside for other requests, {capacity} slots)"
            ),
        }
    }
}

/// Live capacity and state for admitting one class's queued requests in a single pass.
pub(super) struct ClassAdmission<'a> {
    pub(super) class: Class,
    pub(super) free: &'a mut u32,
    pub(super) usable: &'a mut u32,
    pub(super) loan_room: &'a mut u32,
    pub(super) reserve: &'a mut BTreeMap<Class, u32>,
    pub(super) pressed: bool,
    pub(super) highest_blocked: Option<Class>,
    pub(super) from_reserve: &'a BTreeMap<u64, u32>,
    pub(super) now: Timestamp,
}

impl Ledger {
    /// Shared cores a class can use after respecting other classes' floors and waiters.
    pub(super) fn class_room(
        &self,
        class: Class,
        reserve: &BTreeMap<Class, u32>,
        free: u32,
        blocked: bool,
        pressed: bool,
    ) -> u32 {
        if pressed {
            return 0;
        }
        let mut usable = if blocked {
            reserve[&class].min(free)
        } else {
            let below: u32 = reserve
                .iter()
                .filter(|(c, _)| **c > class)
                .map(|(_, r)| r)
                .sum();
            free.saturating_sub(below)
        };
        if class == Class::Idle {
            usable = if self.draining {
                0
            } else {
                usable.min(self.idle_room())
            };
        }
        // A class that must make progress can take one core of outside load while it holds
        // none. If Ignite's own grants fill the shared pool, the class waits for those grants.
        if usable == 0
            && self.committed_cores() < self.limits.cores
            && self.guarantees_a_core(class)
        {
            usable = 1;
        }
        usable
    }

    /// Whether `waiter` may borrow idle tip or express reserve cores.
    pub(super) fn can_borrow(&self, waiter: &Waiter) -> bool {
        matches!(waiter.request.class, Class::Land | Class::Agent)
            && waiter.request.reserve.is_none()
            && !self.express_runs.contains(&waiter.id)
    }

    /// A resource kept free for an earlier waiter can still change hands in this step.
    /// Only a running holder or an unmet memory budget makes the floor unusable.
    pub(super) fn can_use_floor(&self, waiter: &Waiter) -> bool {
        waiter
            .request
            .resources
            .iter()
            .all(|name| self.resource_held(name) < self.limits.capacity(name))
            && self.memory_blocker(waiter).is_none()
    }

    pub(super) fn memory_blocker(&self, waiter: &Waiter) -> Option<Blocker> {
        let alone = self.held.is_empty();
        if let (Some(need), Some(free_mb)) = (waiter.request.memory_mb, self.unclaimed_memory_mb())
            && need > free_mb
            && !alone
        {
            return Some(Blocker::Memory {
                need,
                free: free_mb,
            });
        }
        None
    }

    pub(super) fn non_core_blocker(
        &self,
        waiter: &Waiter,
        trees: &BTreeSet<TreeId>,
        loan_room: u32,
    ) -> Option<Blocker> {
        if self.draining && waiter.request.class == Class::Idle {
            return Some(Blocker::IdlePolicy);
        }
        if self.waits_for_own(waiter, trees, loan_room) {
            return Some(Blocker::OwnLint);
        }
        if let Some(resource) = waiter.request.resources.iter().find_map(|name| {
            let held = self.resource_held(name);
            let ahead = self.kept_for_tip(name, waiter, &[]);
            let capacity = self.limits.capacity(name);
            (held + ahead >= capacity).then(|| Blocker::Resource {
                name: name.clone(),
                capacity,
                held,
                ahead,
            })
        }) {
            return Some(resource);
        }
        self.memory_blocker(waiter)
    }

    /// Admits `class`'s waiters in [`Ledger::served_order`], giving each what it wants from the
    /// remaining `usable` shared cores and `loan_room` borrowed reserve cores. When a request
    /// declines to start short while lower classes can return cores (`Blocker::Reclaiming`), it
    /// keeps its blocker and leaves its cores, resources and memory available for the next
    /// eligible request behind it. Returns the IDs left waiting for cores.
    pub(super) fn admit_class(
        &mut self,
        admission: ClassAdmission<'_>,
        step: &mut Step,
    ) -> Vec<u64> {
        let ClassAdmission {
            class,
            free,
            usable,
            loan_room,
            reserve,
            pressed,
            highest_blocked,
            from_reserve,
            now,
        } = admission;
        let initial_available = *usable + *loan_room;
        let free_at_start = *free;
        let reclaimable = self.reclaimable(class) + self.beyond_shares();
        let order: Vec<u64> = self
            .served_order(class, now)
            .into_iter()
            .map(|w| w.id)
            .collect();
        let mut left = Vec::new();
        let mut trees: BTreeSet<TreeId> = BTreeSet::new();
        for id in order {
            let index = super::index_of(&self.waiting, id);
            let waiter = &self.waiting[index];
            let lendable = if self.can_borrow(waiter) {
                *loan_room
            } else {
                0
            };
            if let Some(blocker) = self.non_core_blocker(waiter, &trees, lendable) {
                step.blocked.push((id, blocker));
                continue;
            }
            let reserved = from_reserve.get(&id).copied().unwrap_or(0);
            // A landing whose lint checks run beside its listing takes no more shared cores than
            // one command may hold, and the rest of what it wants only on loan.
            let own_room = self.room_beside(&waiter.request).unwrap_or(u32::MAX);
            let want = self
                .most_of(waiter)
                .min(own_room.saturating_add(lendable).max(1))
                .saturating_sub(reserved);
            let shared = want.min(*usable).min(own_room);
            let borrowed = (want - shared).min(lendable);
            let cores = shared + borrowed;
            if cores + reserved == 0 && !pressed && self.starts_past_pool(waiter, now) {
                let waiter = self.waiting.remove(index);
                if let Some(beside) = &waiter.request.beside {
                    trees.insert(beside.tree.clone());
                }
                step.granted.push(self.hold_past_pool(waiter, now));
                continue;
            }
            if cores + reserved == 0 {
                let reason = self.core_blocker(
                    class,
                    initial_available,
                    free_at_start,
                    pressed,
                    highest_blocked,
                );
                step.blocked.push((id, reason));
                left.push(id);
                continue;
            }
            // A request on the tip reserve starts at once, whatever it could reclaim.
            if reserved == 0 && reclaimable > 0 && self.waits_to_reclaim(id, cores, now) {
                step.blocked.push((id, Blocker::Reclaiming));
                left.push(id);
                continue;
            }
            let waiter = self.waiting.remove(index);
            *free = free.saturating_sub(shared);
            *usable -= shared;
            *loan_room -= borrowed;
            if let Some(floor_left) = reserve.get_mut(&class) {
                *floor_left = floor_left.saturating_sub(shared);
            }
            if let Some(beside) = &waiter.request.beside {
                trees.insert(beside.tree.clone());
            }
            step.granted
                .push(self.hold(waiter, cores, reserved, borrowed, now));
        }
        left
    }

    /// A one-core step can start even on a busy machine. A larger build or check
    /// can start on one core only if the CPU has room and the command can use more
    /// cores later. Both kinds of start count against the same landing limit.
    fn starts_past_pool(&self, waiter: &Waiter, now: Timestamp) -> bool {
        waiter.request.class == Class::Land
            && waiter.request.reserve.is_none()
            && (self.want_of(waiter) == 1
                || (self.idle_for_land > 0
                    && waiter.request.cores_file.is_some()
                    && (waiter.request.shrinks || waiter.request.grows)))
            && now.seconds_since(waiter.since) >= PAST_POOL_SECONDS
            && self.past_pool(Class::Land) < self.most_past_pool()
    }

    /// The cores past the shared ones that grants of `class` hold.
    pub(super) fn past_pool(&self, class: Class) -> u32 {
        self.held
            .values()
            .filter(|h| h.class == class)
            .map(|h| h.past_pool)
            .sum()
    }

    /// The most cores past the shared ones that landings' grants may hold at once, and that a
    /// tip round's may hold while a single core is idle.
    pub(super) fn most_past_pool(&self) -> u32 {
        (self.limits.cores / 4).max(1)
    }

    /// Grants `waiter` one core that the shared cores do not count.
    pub(super) fn hold_past_pool(&mut self, waiter: Waiter, now: Timestamp) -> Grant {
        let grant = self.hold(waiter, 1, 0, 0, now);
        if let Some(held) = self.held.get_mut(&grant.id) {
            held.past_pool = 1;
        }
        grant
    }

    /// Shares `room` shared cores and `loan_room` idle reserve cores among `class`'s growing
    /// grants that hold less than they want, evenly and earliest first ([`share`]). Returns each
    /// grant that grew with its new size and the shared cores it gained.
    pub(super) fn grow(
        &mut self,
        class: Class,
        mut room: u32,
        loan_room: u32,
    ) -> Vec<(u64, u32, u32)> {
        let borrow_room = if matches!(class, Class::Land | Class::Agent) {
            loan_room
        } else {
            0
        };
        let short: Vec<(u64, u32)> = self
            .held
            .iter()
            .filter(|(_, h)| h.rank() == class && !h.stopping)
            .map(|(&id, h)| (id, self.missing(h)))
            .filter(|&(_, missing)| missing > 0)
            .collect();
        let short = self.one_of_each_landing(short);
        if short.is_empty() || room + borrow_room == 0 {
            return Vec::new();
        }
        let can_borrow: Vec<bool> = short
            .iter()
            .map(|&(id, _)| {
                self.held.get(&id).is_some_and(|h| {
                    matches!(h.class, Class::Land | Class::Agent)
                        && h.reserve.is_none()
                        && !self.express_runs.contains(&id)
                })
            })
            .collect();
        let all_can_borrow = borrow_room > 0 && can_borrow.iter().all(|&ok| ok);
        let first_pool = if all_can_borrow {
            room + borrow_room
        } else {
            room
        };
        let wants: Vec<u32> = short.iter().map(|&(_, missing)| missing).collect();
        let mut grown = Vec::new();
        let remaining_borrow = if all_can_borrow { 0 } else { borrow_room };
        let mut remaining_short = Vec::new();
        for (((id, missing), ok), extra) in short
            .into_iter()
            .zip(can_borrow)
            .zip(share(&wants, first_pool))
        {
            if extra < missing && remaining_borrow > 0 && ok {
                remaining_short.push((id, missing - extra));
            }
            if extra == 0 {
                continue;
            }
            let held = self.held.get_mut(&id).expect("a short grant is held");
            let shared = extra.min(room);
            room -= shared;
            held.cores += extra;
            held.agent_lent += extra - shared;
            // A grant that grew counts all its cores until its use at the new size is known.
            held.usage.reset();
            grown.push((id, held.cores, shared));
        }
        if !remaining_short.is_empty() && remaining_borrow > 0 {
            let wants: Vec<u32> = remaining_short
                .iter()
                .map(|&(_, missing)| missing)
                .collect();
            for ((id, _), extra) in remaining_short
                .into_iter()
                .zip(share(&wants, remaining_borrow))
            {
                if extra == 0 {
                    continue;
                }
                let held = self.held.get_mut(&id).expect("a short grant is held");
                held.cores += extra;
                held.agent_lent += extra;
                held.usage.reset();
                if let Some(entry) = grown.iter_mut().find(|(gid, _, _)| *gid == id) {
                    entry.1 = held.cores;
                } else {
                    grown.push((id, held.cores, 0));
                }
            }
        }
        grown
    }

    /// Why a waiter that passed the resource and memory budget checks received no core.
    pub(super) fn core_blocker(
        &self,
        class: Class,
        available: u32,
        free: u32,
        pressed: bool,
        ahead: Option<Class>,
    ) -> Blocker {
        if available > 0 {
            Blocker::EarlierRequests
        } else if pressed {
            Blocker::MemoryPressure
        } else if free == 0 {
            Blocker::SharedCores {
                total: self.limits.cores,
                committed: self.committed_cores(),
                outside: self.outside_cores(),
            }
        } else if class == Class::Idle && (self.draining || self.idle_room() == 0) {
            Blocker::IdlePolicy
        } else if let Some(ahead) = ahead {
            Blocker::HigherClass(ahead)
        } else {
            Blocker::ClassFloors
        }
    }

    /// Free memory at the last reading, less what the grants made since then usually need.
    pub(super) fn unclaimed_memory_mb(&self) -> Option<u64> {
        self.free_memory_mb.map(|free| {
            let unseen: u64 = self
                .held
                .values()
                .filter(|h| h.unseen_memory)
                .filter_map(|h| h.memory_mb)
                .sum();
            free.saturating_sub(unseen)
        })
    }

    /// Those of `class`'s `waiters` that can start now, by ID in the order given
    /// ([`Ledger::served_order`]), the IDs of those that could start but found no core,
    /// and the number of idle reserve cores the class may borrow beyond `usable`.
    /// Both landings and agents can borrow idle reserve cores to start and grow.
    /// A request that lacks resources or memory goes into `blocked` instead of
    /// either list. A waiter that takes cores from the tip
    /// reserve (`from_reserve`) needs no usable core to start.
    pub(super) fn pick(
        &self,
        class: Class,
        waiters: Vec<&Waiter>,
        usable: u32,
        borrow_at: Option<Timestamp>,
        from_reserve: &BTreeMap<u64, u32>,
        blocked: &mut Vec<(u64, Blocker)>,
    ) -> (Vec<u64>, Vec<u64>, u32) {
        let loan_room = if borrow_at.is_some() && matches!(class, Class::Land | Class::Agent) {
            self.agent_loan_room()
        } else {
            0
        };
        let mut resources: BTreeMap<&str, u32> = BTreeMap::new();
        let mut memory = self.unclaimed_memory_mb();
        let (mut picked, mut left) = (Vec::new(), Vec::new());
        // The picked waiters that need a shared core or a borrowed reserve core.
        let mut shared_count = 0;
        let mut borrowed_count = 0;
        // The landings that already start a command in this step.
        let mut trees: BTreeSet<TreeId> = BTreeSet::new();
        for waiter in waiters {
            if self.draining && waiter.request.class == Class::Idle {
                blocked.push((waiter.id, Blocker::IdlePolicy));
                continue;
            }
            if self.waits_for_own(waiter, &trees, 0) {
                blocked.push((waiter.id, Blocker::OwnLint));
                continue;
            }
            let resource = waiter.request.resources.iter().find_map(|name| {
                let held = self.resource_held(name);
                let ahead = resources.get(name.as_str()).unwrap_or(&0)
                    + self.kept_for_tip(name, waiter, &picked);
                let capacity = self.limits.capacity(name);
                (held + ahead >= capacity).then(|| Blocker::Resource {
                    name: name.clone(),
                    capacity,
                    held,
                    ahead,
                })
            });
            if let Some(resource) = resource {
                blocked.push((waiter.id, resource));
                continue;
            }
            // Memory delays a command only while something else runs that could free some:
            // with nothing running, waiting would never end.
            let alone = self.held.is_empty() && picked.is_empty();
            if let (Some(need), Some(free)) = (waiter.request.memory_mb, memory)
                && need > free
                && !alone
            {
                blocked.push((waiter.id, Blocker::Memory { need, free }));
                continue;
            }
            let on_reserve = from_reserve.get(&waiter.id).is_some_and(|&r| r > 0);
            if !on_reserve {
                if shared_count < usable {
                    shared_count += 1;
                } else if self.can_borrow(waiter) && borrowed_count < loan_room {
                    borrowed_count += 1;
                } else {
                    left.push(waiter.id);
                    continue;
                }
            }
            for name in &waiter.request.resources {
                *resources.entry(name).or_default() += 1;
            }
            if let (Some(need), Some(free)) = (waiter.request.memory_mb, memory.as_mut()) {
                *free = free.saturating_sub(need);
            }
            if let Some(beside) = &waiter.request.beside {
                trees.insert(beside.tree.clone());
            }
            picked.push(waiter.id);
        }
        (picked, left, loan_room)
    }
}
