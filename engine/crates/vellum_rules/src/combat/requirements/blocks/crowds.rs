//! "Must be blocked by two or more creatures if able"
//! ([`BlockedBy::AtLeastIfAble`](vellum_card::BlockedBy::AtLeastIfAble)) in the search for the most
//! blocking requirements a legal declaration of blockers can obey.
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use crate::continuous::combat_rules::{combat_requirement_count, crowd_requirements};
use crate::layout::Layout;
use crate::state::{Rules, State};
use crate::table::GameTable;

/// The requirements of one attacker to be blocked by some number of creatures or more: each number
/// with how many requirements name it, the smallest number first. Under [CR 509.1c], each counts
/// once among "the number of requirements that are being obeyed" while that many creatures block.
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[derive(Clone, Default)]
pub(super) struct Crowds(Vec<(u16, u32)>);

impl Crowds {
    /// Those that `rules`, the rule changes on the attacker that say one, make for it.
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        attacker: L::Slot,
        rules: Rules,
    ) -> Self {
        let mut crowds = Vec::new();
        if rules.is_empty() {
            return Self(crowds);
        }
        for (id, least) in crowd_requirements(t).filter(|&(id, _)| rules.contains(id)) {
            let times = combat_requirement_count(s, t, attacker, Rules::NONE.with(id));
            let times = u32::try_from(times).expect("fewer requirements than fit in u32");
            crowds.push((least, times));
        }
        vellum_kernel::sorting::by(&mut crowds, |a, b| a.0.cmp(&b.0));
        Self(crowds)
    }

    pub(super) const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many of them `blockers` creatures obey.
    pub(super) fn obeyed(&self, blockers: u16) -> u32 {
        (self.0.iter())
            .filter(|&&(least, _)| least <= blockers)
            .map(|&(_, times)| times)
            .sum()
    }

    /// Those that `blockers` creatures don't obey, with how many more blockers each needs.
    pub(super) fn beyond(&self, blockers: u16) -> impl Iterator<Item = (u32, u32)> + '_ {
        (self.0.iter())
            .filter(move |&&(least, _)| least > blockers)
            .map(move |&(least, times)| (u32::from(least - blockers), times))
    }

    /// The number of blockers that obeys them all.
    pub(super) fn most(&self) -> u16 {
        self.0.last().map_or(0, |&(least, _)| least)
    }
}
