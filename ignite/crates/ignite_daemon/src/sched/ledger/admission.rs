//! Admission decisions for one class of queued commands.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ignite_core::protocol::Class;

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

    /// Fixed commands can fill the shared pool for minutes while even a subsecond
    /// landing check waits. Give the first runnable landing one idle reserve core
    /// through the same recallable loan as agent work. Other requests ranked in
    /// `land` and the express lane's own requests keep their usual budgets.
    fn landing_can_borrow(&self, id: u64) -> bool {
        let request = &self.waiting[super::index_of(&self.waiting, id)].request;
        request.class == Class::Land
            && request.reserve.is_none()
            && !self.express_runs.contains(&id)
            && self.guarantees_a_core(Class::Land)
            && self.agent_loan_room() > 0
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
    /// Agents can also use their loans to grow. A landing can only borrow to start.
    /// A request that lacks resources or memory goes into `blocked` instead of
    /// either list. A waiter that takes cores from the tip
    /// reserve (`from_reserve`) needs no usable core to start.
    pub(super) fn pick(
        &self,
        class: Class,
        waiters: Vec<&Waiter>,
        usable: u32,
        can_borrow: bool,
        from_reserve: &BTreeMap<u64, u32>,
        blocked: &mut Vec<(u64, Blocker)>,
    ) -> (Vec<u64>, Vec<u64>, u32) {
        let mut loan_room = if can_borrow && class == Class::Agent {
            self.agent_loan_room()
        } else {
            0
        };
        let mut resources: BTreeMap<&str, u32> = BTreeMap::new();
        let mut memory = self.unclaimed_memory_mb();
        let (mut picked, mut left) = (Vec::new(), Vec::new());
        // The picked waiters that need a usable core.
        let mut sharing = 0;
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
                if sharing >= usable + loan_room {
                    left.push(waiter.id);
                    continue;
                }
                sharing += 1;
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
        if can_borrow
            && class == Class::Land
            && picked.is_empty()
            && let Some(&id) = left.first()
            && self.landing_can_borrow(id)
        {
            picked.push(left.remove(0));
            loan_room = 1;
        }
        (picked, left, loan_room)
    }
}
