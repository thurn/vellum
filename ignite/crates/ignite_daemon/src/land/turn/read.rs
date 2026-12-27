//! Whether the last recheck of a landing still answers the next one.

use std::collections::HashSet;

use ignite_core::ids::Commit;

use super::super::stale::touches;
use super::Turns;
use crate::server::Context;

/// What the checks of a complete recheck read, all of which passed.
pub(super) struct Read {
    onto: Commit,
    paths: HashSet<String>,
    /// Whether `staging` has changed none of it since `onto`, so that the next recheck finds its
    /// results in the cache (see [`Turns::weigh`]).
    holds: bool,
}

impl Turns {
    /// Keeps what a recheck onto the `staging` commit `onto` read, when its checks have passed. A
    /// recheck in two parts notes each.
    pub(in crate::land) fn note_reads(&mut self, onto: &Commit, reads: HashSet<String>) {
        match &mut self.read {
            Some(read) if read.onto == *onto => read.paths.extend(reads),
            read => {
                *read = Some(Read {
                    onto: onto.clone(),
                    paths: reads,
                    holds: false,
                });
            }
        }
    }

    /// Whether the last complete recheck answers the next one.
    pub(super) fn answered(&self) -> bool {
        self.read.as_ref().is_some_and(|read| read.holds)
    }

    pub(in crate::land) fn forget_reads(&mut self) {
        self.read = None;
    }

    /// Decides again whether the last complete recheck answers the next one, because `staging` has
    /// changed nothing that it read. The next pass may then be a turn however long that recheck
    /// took. If it has more to run after all, the turn still ends at its limit.
    ///
    /// At 6:09 PM Pacific on December 26, 2026, a landing lost the tip after a recheck of 611
    /// seconds. It was denied a turn because of that time, and lost the next two passes as well.
    pub(in crate::land) fn weigh(&mut self, ctx: &Context) {
        let kept = self.kept.is_some();
        let Some(read) = &mut self.read else { return };
        let staging = &ctx.config.repository.staging;
        let landed = ctx.git.known_tip(staging);
        let landed = landed.and_then(|tip| ctx.git.changed(&read.onto, &tip));
        // Without a known input nothing says what the next recheck runs.
        read.holds = kept
            && !read.paths.is_empty()
            && landed.is_ok_and(|landed| !touches(&landed, &read.paths));
    }

    /// Notes that a complete recheck has just ended, which [`Turns::weigh`] has not weighed yet.
    pub(super) fn read_again(&mut self) {
        if let Some(read) = &mut self.read {
            read.holds = false;
        }
    }
}
