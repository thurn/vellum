//! The spells and abilities on the stack that a target spec chooses from.
//!
//! Implements: none. Finds the entries; the parent module owns the rules.

use super::{Itself, TargetSet};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Abilities, TargetKind};
use crate::layout::Layout;
use crate::state::{StackEntry, StackItem, State};

/// What a spec that targets abilities of `kinds` chooses from, for `itself`: out of line, so
/// that a game without such a spec runs the object and player paths as before.
#[cold]
#[inline(never)]
pub(super) fn ability_domain<L: Layout>(
    s: &State<L>,
    kind: TargetKind,
    itself: Itself<L>,
) -> TargetSet<L> {
    let kinds = kind.abilities().expect("an ability");
    let below = s.stack().len() - usize::from(itself.on_stack);
    TargetSet {
        objects: Bitboard::EMPTY,
        players: PlayerSet::NOBODY,
        abilities: abilities(s, kinds, below),
    }
}

/// The activated and triggered abilities of `kinds` on the stack below `below`, by place
/// ([`TargetSet::abilities`]). Mana abilities never go on the stack (see CR 605.3b).
pub(super) fn abilities<L: Layout>(s: &State<L>, kinds: Abilities, below: usize) -> u64 {
    let mut places = 0;
    for (place, entry) in s.stack().iter().enumerate().take(below.min(64)) {
        let triggered = match entry.item {
            StackItem::Spell { .. } => continue,
            StackItem::Activated { .. } => false,
            StackItem::Triggered { .. } => true,
        };
        if kinds.include(triggered) {
            places |= 1 << place;
        }
    }
    places
}

/// The spells that have entries in the stack list, as objects.
pub(crate) fn spells<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    s.stack()
        .iter()
        .filter_map(StackEntry::spell)
        .map(|r| r.slot)
        .collect()
}
