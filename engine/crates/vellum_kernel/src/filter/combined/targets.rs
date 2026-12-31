//! Whether a spell or ability targets something a filter names ([`vellum_card::Filter::Targets`]).
//!
//! Implements: CR 115.9b, CR 115.9c

use vellum_card::{Objects, Players, Recipients, Words};

use crate::filter::{Evaluate, is_for};
use crate::ids::{Seat, SlotId as _};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the spell or ability in `slot` targets what `what` names ([CR 115.9b]): "An object
/// that looks for a '[spell or ability] that targets [something]' checks the current state of
/// that spell or ability's targets. If an object it targets is still in the zone it's
/// expected to be in or a player it targets is still in the game, that target's current
/// information is used, even if it's not currently legal for that spell or ability. If an
/// object it targets is no longer in the zone it's expected to be in or a player it targets is
/// no longer in the game, that target is ignored; its last known information is not used."
///
/// With `only` ([CR 115.9c]): "An object that looks for a '[spell or ability] that targets
/// only [something]' checks the number of different objects or players that were chosen as
/// targets of that spell or ability when it was put on the stack (as modified by effects that
/// changed those targets), not the number of those objects or players that are currently legal
/// targets. If that number is one (even if the spell or ability targets that object or player
/// multiple times), the current state of that spell or ability's target is checked as
/// described in rule 115.9b."
///
/// The reader passes the slot of the filter's source plus one as `x`, for "this creature";
/// with `x` 0 there is no source and nothing is "this". A resolving spell has lost its entry on
/// the stack, so all it can say is whether it targets "this" ([`State::resolving_spell_targets`]),
/// in a game where a replacement of damage asks. Out of line: only a game with such a filter
/// comes here.
///
/// [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b
/// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn spell_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    what: &Recipients,
    only: bool,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let spell = s.object_ref(slot);
    let Some(entry) = s.spell(spell).and_then(|spell| s.spell_entry(spell)) else {
        return !only
            && matches!(what, Recipients::Permanents(Objects::This))
            && x.checked_sub(1)
                .and_then(|index| usize::try_from(index).ok())
                .and_then(L::Slot::try_from_index)
                .is_some_and(|source| s.resolving_spell_targets(spell, s.object_ref(source)));
    };
    let targets = crate::layout::Queue::as_slice(&entry.targets);
    targets_match(s, t, targets, what, only, you, words, x)
}

/// Whether a spell or ability whose chosen targets are `targets` targets what `what` names,
/// read as [`vellum_card::Filter::Targets`] is: [`spell_targets`] for a spell on the stack, and for a
/// spell whose targets are still being chosen, the ones it would have.
#[allow(clippy::too_many_arguments)]
pub fn targets_match<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    targets: &[crate::stack::Target<L>],
    what: &Recipients,
    only: bool,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    if only {
        // A target chosen for two instances of the word "target" is one target here.
        let mut first = targets
            .iter()
            .map(|target| (target.as_object(), target.as_player(), target.as_ability()));
        let Some(one) = first.next() else {
            return false;
        };
        if first.any(|other| other != one) {
            return false;
        }
    }
    targets
        .iter()
        .any(|&target| targeted_is(s, t, target, what, you, words, x))
}

/// Whether one chosen target is what `what` names, read as [`spell_targets`] says.
fn targeted_is<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: crate::stack::Target<L>,
    what: &Recipients,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let (players, objects) = match what {
        Recipients::Players(players) => (Some(players), None),
        Recipients::Permanents(objects) => (None, Some(objects)),
        Recipients::Both(players, objects) => (Some(players), Some(objects)),
        Recipients::AttackedBy(_)
        | Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => (None, None),
    };
    let source = x
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok());
    if let Some(object) = target.as_object() {
        if !s.is_current(object) {
            return false;
        }
        let Some(objects) = objects else {
            return false;
        };
        let is_source = source.is_some_and(|index| object.slot.index() == index);
        // "A single creature other than [this]" is every one of a set but the source.
        let (objects, other) = if let Objects::Other(of) = objects {
            (*of, true)
        } else {
            (objects, false)
        };
        if let Objects::All { zone, filter } = objects {
            return !(other && is_source)
                && s.object(object.slot).zone == *zone
                && filter.matches(s, t, object.slot, you, words);
        }
        return matches!(objects, Objects::This) && is_source;
    }
    if target.as_ability().is_some() {
        return crate::filter::aimed::is_named(s, t, target, objects, you, words, x);
    }
    match (target.as_player(), players) {
        (Some(player), Some(Players::Enchanted)) => {
            s.players().contains(player)
                && source
                    .and_then(L::Slot::try_from_index)
                    .is_some_and(|slot| s.object(slot).enchanted_player() == Some(player))
        }
        (Some(player), Some(players)) => {
            s.players().contains(player) && is_for(players, player, you)
        }
        _ => false,
    }
}
