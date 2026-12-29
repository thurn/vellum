//! A build that runs alone in a cloud container takes the cores nothing else wants.
//!
//! One command holds at most two thirds of a machine's shared cores, so that other sessions'
//! commands can start. A container runs one session, and two thirds of its 4 cores is 2: in the
//! 24 hours to 3:30 AM Pacific on 2026-12-23, none of the 515 cloud builds longer than two minutes
//! averaged more than 2.1 cores, though nothing else ran beside most of them. So where
//! [`Limits::one_session`] is set:
//!
//! - A build is granted cores up to two thirds, as anywhere. In the same step, if no request
//!   waits for cores and no grant is short of its own two thirds, it takes the free ones too.
//! - While a request of any class but `idle` waits for cores, or a grant is short, each such
//!   build gives one core back on each step until it is down to two thirds. So a second build
//!   leaves both with 2 of 4 cores.
//!
//! A lint check that waits for its own landing's listing build waits for no other cores, so it
//! does not count as such a request. The free cores it needs are left to it all the same
//! (`beside.rs`).
//!
//! Only a command that can return a core while it runs takes part: one that shrinks or rereads
//! its cores file.
//!
//! A test runner cannot: it keeps the number of threads it started with. A landing's run that was
//! granted 1 or 2 of 4 cores therefore stayed there to its end, while the rest of the container
//! was idle. So there a test runner starts a thread per core, and one more for
//! every four, whatever its grant
//! ([`Limits::test_threads`]). Its grant stays its share, and a command that starts beside it
//! gets the other cores. The two then compete for the CPU until one of them ends. A fleet
//! machine's test runner starts as many threads as its grant may grow to.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::protocol::Class;
use ignite_core::traits::Reserve;

use super::{GrantRequest, Held, Ledger, Limits, share};

impl Limits {
    /// These limits for a machine that runs one session's commands and nobody else's.
    #[must_use]
    pub fn for_one_session(self) -> Self {
        Self {
            one_session: true,
            ..self
        }
    }

    /// The most cores a build may hold while nothing else wants them: every shared core where
    /// one session has the machine to itself, and [`Limits::max_per_command`] elsewhere.
    pub fn max_alone(&self) -> u32 {
        if self.one_session {
            self.cores.max(1)
        } else {
            self.max_per_command()
        }
    }

    /// The cores a listing that may compile asks for: all of them where one session has the
    /// machine to itself, since it gives them back as a build does, and one elsewhere.
    pub fn listing_cores(&self) -> u32 {
        if self.one_session {
            self.max_alone()
        } else {
            1
        }
    }

    /// The test threads of a command of `class`, if not its grant's size. A test runner keeps the
    /// number of threads it starts with, so one that starts on part of a grant must not take its
    /// count from that part.
    ///
    /// Where one session has the machine to itself: one per core and one more for every four,
    /// whatever the grant. Tests that wait for a process they started leave a core idle: 5,584
    /// tests used 2.9 of 4 cores on 4 threads, 3.1 on 5 and 3.3 on 6, in 122, 107 and 104 seconds.
    ///
    /// On a fleet machine: the cores a grant that grows may grow to, of the `grows_to` its command
    /// asked for. A landing's run of 16 tests was granted 1 of the 3 cores it asked for, ran them
    /// one after another for 199 seconds, and held 3 cores at its end.
    ///
    /// A tip round's command before `master` moves does the same, up to the size of the tip
    /// reserve, whose idle cores it grows into at once. On December 29, 2026 a round's run of the
    /// tests took 511 seconds and 509 CPU-seconds, on the one core of the reserve that was free
    /// when it started. The limit is the reserve because agents' and landings' commands usually
    /// hold the shared cores, which a round's command grows into last.
    ///
    /// `None` leaves the grant's size, as for a fleet command whose grant cannot grow and for work
    /// that is held to a number of cores: a platform sweep's or an audit's, other `tip` work, and
    /// the `batch` and `idle` classes.
    pub fn test_threads(
        &self,
        class: Class,
        reserve: Option<Reserve>,
        grows_to: Option<u32>,
    ) -> Option<u32> {
        if class == Class::Tip
            && matches!(reserve, Some(Reserve::TipBuild | Reserve::TipRound))
            && self.tip_build > 0
        {
            let most = self.max_per_command().min(self.tip_build);
            return grows_to.map(|asked| asked.clamp(1, most));
        }
        if !matches!(class, Class::Land | Class::Agent) || reserve.is_some() {
            return None;
        }
        if self.one_session {
            return Some(self.max_alone() + self.max_alone() / 4);
        }
        grows_to.map(|asked| asked.clamp(1, self.max_per_command().max(1)))
    }

    /// The cores `request` may grow to while nothing else wants them, if that is more than it
    /// may hold otherwise.
    pub(super) fn alone_to(&self, request: &GrantRequest) -> Option<u32> {
        let returns = request.cores_file.is_some() && (request.shrinks || request.grows);
        let most = request.cores.min(self.max_alone());
        (returns
            && request.class != Class::Idle
            && request.reserve.is_none()
            && most > self.max_for(request))
        .then_some(most)
    }
}

impl Ledger {
    /// Lets an adopted grant that asked for `asked` cores keep, grow to and give back the cores
    /// beyond two thirds.
    pub(in crate::sched) fn adopt_alone(&mut self, id: u64, asked: u32) {
        let most = asked.min(self.limits.max_alone());
        if most > self.limits.max_per_command()
            && let Some(held) = self.held.get_mut(&id)
            && held.class != Class::Idle
        {
            held.alone_to = Some(most);
        }
    }

    /// The cores `held` has beyond what one command may hold beside others.
    fn beyond_share(&self, held: &Held) -> u32 {
        if held.alone_to.is_some() && !held.stopping {
            held.cores.saturating_sub(self.limits.max_per_command())
        } else {
            0
        }
    }

    /// The cores in use, by grants and by processes outside Ignite, past those shared.
    pub(super) fn over(&self) -> u32 {
        (self.outside_cores() + self.committed_cores()).saturating_sub(self.limits.cores)
    }

    /// The cores lone builds would give back to a request that waits.
    pub(super) fn beyond_shares(&self) -> u32 {
        self.held.values().map(|h| self.beyond_share(h)).sum()
    }

    /// Shares the cores left free among the builds that may hold more than two thirds, or, while
    /// another command wants cores, takes one back from each that does. `waiting` holds the
    /// requests left waiting for cores, and `resized` the grants this step already changed, to
    /// which it adds the ones it changes.
    pub(super) fn resize_alone(
        &mut self,
        waiting: &BTreeSet<u64>,
        pressed: bool,
        resized: &mut Vec<(u64, u32)>,
    ) {
        if !self.limits.one_session {
            return;
        }
        let wanted = self
            .waiting
            .iter()
            .any(|w| waiting.contains(&w.id) && w.request.class != Class::Idle)
            || self
                .held
                .values()
                .any(|h| h.class != Class::Idle && self.missing(h) > 0);
        let committed = self.committed_cores();
        let changes: BTreeMap<u64, u32> = if wanted || committed > self.limits.cores {
            self.held
                .iter()
                .filter(|(id, h)| {
                    self.beyond_share(h) > 0 && !resized.iter().any(|(done, _)| done == *id)
                })
                .map(|(&id, h)| (id, h.cores - 1))
                .collect()
        } else if pressed {
            BTreeMap::new()
        } else {
            let free = self
                .limits
                .cores
                .saturating_sub(self.outside_cores() + committed + self.wanted_by_lints());
            let (ids, wants): (Vec<u64>, Vec<u32>) = self
                .held
                .iter()
                // Growing an idle build would discard the measurements that let it lend.
                .filter(|(_, h)| !h.stopping && !h.usage.idle(h.cores))
                .filter_map(|(&id, h)| Some((id, h.alone_to?.saturating_sub(h.cores))))
                .filter(|&(_, missing)| missing > 0)
                .unzip();
            ids.into_iter()
                .zip(share(&wants, free))
                .filter(|&(_, extra)| extra > 0)
                .map(|(id, extra)| (id, self.held[&id].cores + extra))
                .collect()
        };
        for (id, &cores) in &changes {
            let held = self.held.get_mut(id).expect("a resized grant is held");
            if cores > held.cores {
                // A grant that grew counts all its cores until its use at the new size is known.
                held.usage.reset();
            }
            held.cores = cores;
        }
        resized.extend(changes);
    }
}
