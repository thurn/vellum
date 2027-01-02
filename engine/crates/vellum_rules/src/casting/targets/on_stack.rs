//! The spells and abilities on the stack that a target spec chooses from.
//!
//! Implements: none. Finds the entries; the parent module owns the rules.

use super::{Itself, TargetSet};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Abilities, TargetSpec};
use crate::filter::{self, Filter};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, StackEntry, StackItem, State, Zone};
use crate::table::GameTable;
use vellum_card::{Colors, Types};
use vellum_kernel::stacks::TriggerBatch as _;

/// What a spec that targets abilities of `kinds` chooses from, for `itself`: out of line, so
/// that a game without such a spec runs the object and player paths as before.
#[cold]
#[inline(never)]
pub(super) fn ability_domain<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
) -> TargetSet<L> {
    let kinds = spec.kind.abilities().expect("an ability");
    let below = s.stack().len() - usize::from(itself.on_stack);
    let mut abilities = abilities(s, kinds, below);
    let parts = if let Filter::All(parts) = spec.filter {
        parts
    } else {
        core::slice::from_ref(&spec.filter)
    };
    for (place, entry) in s.stack().iter().enumerate().take(64) {
        let admitted = parts.iter().all(|&part| {
            // "Target activated or triggered ability you control": its controller is the
            // player who put it on the stack (see CR 113.8).
            if let Filter::Whose(players) = part {
                s.is_for(players, entry.controller(), you)
            } else if let Filter::Types(types) = part {
                // "From an enchantment source".
                source_types(s, t, entry).intersects(types)
            } else if let Filter::Not(&Filter::Types(types)) = part {
                // "From a noncreature source". An artifact creature is a creature source.
                !source_types(s, t, entry).intersects(types)
            } else if part == Filter::Colorless {
                // "From a colorless source".
                source_colors(s, t, entry).is_empty()
            } else if let Filter::Supertypes(supertypes) = part {
                // "From another legendary source".
                source_supertypes(s, t, entry).intersects(supertypes)
            } else if part == Filter::Not(&Filter::Commander) {
                // "From a source that's not a commander": a commander is one wherever it is
                // (see CR 903.3).
                entry
                    .source()
                    .is_none_or(|source| !s.holds_commander(source.slot))
            } else {
                true
            }
        });
        // "From another source": not an ability of the permanent whose ability targets. One that has
        // left and come back is another object (see CR 400.7).
        let admitted = admitted && !(spec.other && source.is_some() && entry.source() == source);
        // "Loyalty ability of a planeswalker" (see CR 606.2).
        let admitted = admitted
            && (kinds != Abilities::Loyalty
                || entry
                    .ability_in(t)
                    .is_some_and(vellum_card::Ability::is_loyalty)
                    && source_types(s, t, entry).intersects(Types::PLANESWALKER));
        if !admitted {
            abilities &= !(1 << place);
        }
    }
    TargetSet {
        objects: Bitboard::EMPTY,
        players: PlayerSet::NOBODY,
        abilities,
    }
}

/// The card types of the source of the ability `entry`, as it is now, or as it last was where
/// it has left its zone (see CR 608.2h): "if it's no longer in that zone ... the effect uses
/// the object's last known information." A source that left with nothing kept of it, such as a
/// card discarded to channel it, has the types its card prints. An emblem's ability has no
/// source, so it has none.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed face of a source that has left and kept nothing"
)]
fn source_types<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Types {
    let Some(source) = entry.source() else {
        return Types::NONE;
    };
    let object = s.object(source.slot);
    if s.is_current(source) && object.zone() != Zone::Nowhere && !object.is_phased_out() {
        return s.types(t, source.slot);
    }
    s.last_known(source).map_or_else(
        || t.def(entry.card()).face(entry.face()).types,
        |row| row.derived.types,
    )
}

/// The supertypes of the source of the ability `entry`, read when [`source_types`] reads its
/// types.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed face of a source that has left and kept nothing"
)]
fn source_supertypes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> vellum_card::Supertypes {
    let Some(source) = entry.source() else {
        return vellum_card::Supertypes::NONE;
    };
    let object = s.object(source.slot);
    if s.is_current(source) && object.zone() != Zone::Nowhere && !object.is_phased_out() {
        return s.supertypes(t, source.slot);
    }
    s.last_known(source).map_or_else(
        || t.def(entry.card()).face(entry.face()).supertypes,
        |row| row.derived.supertypes,
    )
}

/// The colors of the source of the ability `entry`, read when [`source_types`] reads its types.
/// An emblem's ability has no source, and an emblem has no color.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed face of a source that has left and kept nothing"
)]
fn source_colors<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Colors {
    let Some(source) = entry.source() else {
        return Colors::NONE;
    };
    let object = s.object(source.slot);
    if s.is_current(source) && object.zone() != Zone::Nowhere && !object.is_phased_out() {
        return s.colors(t, source.slot);
    }
    s.last_known(source).map_or_else(
        || t.def(entry.card()).face(entry.face()).colors,
        |row| row.derived.colors,
    )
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

/// Those of `places`, abilities on the stack, that target what `spec`, "target spell or ability that
/// targets [something]", asks ([`Filter::Targets`]). What else the filter asks describes the spells
/// alone. It reads the targets' current state (see CR 115.9b).
#[cold]
#[inline(never)]
pub(super) fn aimed_abilities<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
    mut places: u64,
) -> u64 {
    let words = super::printed_on(s, itself, source);
    let x = source.map_or(0, |source| filter::source_as_x(source.slot));
    for (place, entry) in s.stack().iter().enumerate().take(64) {
        if places & (1 << place) != 0
            && !filter::ability_targets(s, t, entry, &spec.filter, you, &words, x)
        {
            places &= !(1 << place);
        }
    }
    places
}

/// How many spells or abilities `abilities` names, counting every copy of a batched entry.
#[inline]
pub(super) fn count_abilities<L: Layout>(s: &State<L>, mut abilities: u64) -> u64 {
    if !L::Batch::SUPPORTED {
        return u64::from(abilities.count_ones());
    }
    let mut total = 0u64;
    let stack = s.stack();
    while abilities != 0 {
        let place = abilities.trailing_zeros() as usize;
        abilities &= abilities - 1;
        total = total.saturating_add(stack[place].batch.count());
    }
    total
}

/// The spells that have entries in the stack list, as objects.
pub(crate) fn spells<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    s.stack()
        .iter()
        .filter_map(StackEntry::spell)
        .map(|r| r.slot)
        .collect()
}
