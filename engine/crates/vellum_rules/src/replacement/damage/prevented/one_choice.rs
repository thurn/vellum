//! One choice for all the damage dealt at the same time, among the abilities that put counters on
//! their own permanents instead of it.
//!
//! Implements: none. The parent module keeps what each ability does for the damage.

use super::super::{Candidate, Change, Key};
use super::{Prevented, Removal};
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use vellum_kernel::Number as _;

impl<L: Layout> Prevented<L> {
    /// Leaves out of `found` each ability that would put counters on its own permanent instead of the
    /// damage ([`Change::AsCountersOnThis`]), and each effect that would remove counters from the
    /// permanent that began it ([`Change::RemoveCounters`]), once another of them has done so for damage dealt
    /// at the same time. That damage is one event (see CR 510.2), so the player who is dealt it
    /// chooses among them once.
    pub(in crate::replacement::damage) fn keep_choice(
        &self,
        s: &State<L>,
        found: &mut [Option<Candidate<L::Slot>>],
    ) {
        let on_this = |c: &Candidate<L::Slot>| match (c.change, c.key) {
            (Change::AsCountersOnThis { .. }, Key::Ability(by, ability)) => {
                Some((s.object_ref(by), Some(ability)))
            }
            (Change::RemoveCounters { .. }, Key::Shield(began)) => {
                super::super::by_maker::maker(s, began).map(|maker| (maker, None))
            }
            _ => None,
        };
        // An ability that prevents one damage for each counter it removes has nothing left to
        // offer once damage dealt at the same time has claimed them all.
        for place in found.iter_mut() {
            if let Some(Candidate {
                change:
                    Change::PreventForRemoval {
                        removes: (kind, Removal::EachPrevented),
                        ..
                    },
                key: Key::Ability(by, ability),
                ..
            }) = *place
                && self.unclaimed(s, (by, ability), kind).is_zero()
            {
                *place = None;
            }
        }
        let chosen = (found.iter().flatten().filter_map(on_this)).find(|&(by, ability)| {
            (self.rows.iter().flatten())
                .any(|row| row.on == by && row.ability == ability && row.instead.is_some())
        });
        if chosen.is_none() {
            return;
        }
        for place in found {
            if place
                .as_ref()
                .and_then(on_this)
                .is_some_and(|this| Some(this) != chosen)
            {
                *place = None;
            }
        }
    }
}

/// The abilities that put counters on their own permanents instead of the damage
/// ([`Change::AsCountersOnThis`]) and the effects that remove counters from theirs
/// ([`Change::RemoveCounters`]), but for the first of all: each changes those of another permanent.
pub(in crate::replacement::damage) fn others_on_this<S: Copy>(
    found: &[Option<Candidate<S>>],
) -> Vec<Candidate<S>> {
    (found.iter().flatten().copied())
        .filter(|c| {
            matches!(
                c.change,
                Change::AsCounters { .. }
                    | Change::AsCountersOnThis { .. }
                    | Change::RemoveCounters { .. }
            )
        })
        .skip(1)
        .filter(|c| !matches!(c.change, Change::AsCounters { .. }))
        .collect()
}
