//! Admission decisions for one class of queued commands.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::order::share;
use super::{Ledger, Waiter};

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

    /// Gives `shared_left` shared cores and `loan_left` borrowed reserve cores to the picked
    /// waiters in order: each gets what it wants (less any tip reserve cores in `from_reserve`)
    /// before the next gets anything. Only waiters that [`Self::can_borrow`] take from
    /// `loan_left`. Returns `(shared, borrowed, reserved)` for each picked waiter.
    pub(super) fn fill(
        &self,
        picked: &[u64],
        mut shared_left: u32,
        mut loan_left: u32,
        from_reserve: &BTreeMap<u64, u32>,
    ) -> Vec<(u32, u32, u32)> {
        picked
            .iter()
            .map(|&id| {
                let reserved = from_reserve.get(&id).copied().unwrap_or(0);
                let waiter = &self.waiting[super::index_of(&self.waiting, id)];
                let want = self.want_of(waiter).saturating_sub(reserved);
                let shared = want.min(shared_left);
                shared_left -= shared;
                let borrowed = if self.can_borrow(waiter) {
                    (want - shared).min(loan_left)
                } else {
                    0
                };
                loan_left -= borrowed;
                (shared, borrowed, reserved)
            })
            .collect()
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
        let mut trees = BTreeSet::new();
        for waiter in waiters {
            if self.draining && waiter.request.class == Class::Idle {
                blocked.push((waiter.id, Blocker::IdlePolicy));
                continue;
            }
            if self.waits_for_own(waiter, &trees) {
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
            trees.extend(waiter.request.beside.as_ref().map(|b| &b.tree));
            picked.push(waiter.id);
        }
        (picked, left, loan_room)
    }
}
