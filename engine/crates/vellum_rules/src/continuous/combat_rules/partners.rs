//! Which creatures a creature can't attack or block without: "This creature can't attack unless a
//! black or green creature also attacks." ([`Governed::UnlessAlso`]).
//!
//! Implements: none. Reads the restrictions that the declarations obey (CR 508.1c, CR 509.1b).

use vellum_card::{Filter, Governed, Objects, Words};

use super::{attached_makers, combat_rules_on};
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// A creature that another needs beside it: one that the filter accepts, read for this player and
/// in these words, those of the permanent that says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Partner {
    with: Filter,
    you: Seat,
    words: Words,
}

impl Partner {
    /// Whether the creature in `slot` is one.
    pub(crate) fn is<L: Layout>(&self, s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
        self.with.matches(s, t, slot, self.you, &self.words)
    }
}

/// Whether some card of the game says it.
#[inline]
pub(crate) fn partners_possible(t: &GameTable) -> bool {
    (t.rules_of(RuleKind::Alone).iter())
        .any(|id| matches!(t.rule(id).what, Governed::UnlessAlso { .. }))
}

/// Each partner without which the creature in `slot` can't attack, or with `attacks` false can't
/// block. A rule of its own is read for its controller, and one of an Aura or Equipment for the
/// controller of that.
#[cold]
#[inline(never)]
pub(crate) fn partners_needed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    attacks: bool,
) -> Vec<Partner> {
    let mut needed = Vec::new();
    for id in combat_rules_on(s, t, slot)
        .common(t.rules_of(RuleKind::Alone))
        .iter()
    {
        let Governed::UnlessAlso {
            attack,
            block,
            creatures,
            with,
        } = t.rule(id).what
        else {
            continue;
        };
        if !(if attacks { attack } else { block }) {
            continue;
        }
        let mut said_by = |maker| {
            needed.push(Partner {
                with,
                you: s.controller(maker),
                words: s.words_of(maker),
            });
        };
        if creatures == Objects::AttachedTo {
            attached_makers(s, t, slot, id).for_each(&mut said_by);
        } else {
            said_by(slot);
        }
    }
    needed
}
