//! Opponent-controlled rule restrictions: search prevention, discard/sacrifice prevention, and
//! opponent targeting restrictions on battlefield permanents and graveyard cards.
//!
//! Implements: none. Reads rule changes for opponent search, discard, sacrifice, and targeting.

use vellum_card::{Governed, Objects};

use super::{GameTable, Layout, RuleKind, Rules, Seat, State, makers};
use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::filter::Evaluate;

/// Whether spells and abilities `controller` controls can't cause `controller` to search their
/// library (see [CR 101.2], see [CR 701.23]). One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 701.23]: https://yawgatog.com/resources/magic-rules/#R70123
#[inline]
pub(crate) fn cant_search_own_library<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantSearchLibraryByOpponents);
    !of_kind.is_empty() && has_rule(s, of_kind, controller)
}

/// Whether spells and abilities `source_controller` controls can't cause `affected` to discard
/// cards or sacrifice permanents (see [CR 101.2], see [CR 701.9], see [CR 701.21]). Does not
/// apply to costs, `affected`'s own spells or abilities, cleanup discards, or state-based actions.
/// One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 701.9]: https://yawgatog.com/resources/magic-rules/#R7019
/// [CR 701.21]: https://yawgatog.com/resources/magic-rules/#R70121
#[inline]
pub(crate) fn cant_cause_discard_or_sacrifice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    affected: Seat,
    source_controller: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantCauseDiscardOrSacrifice);
    !of_kind.is_empty()
        && s.opponents_of(affected).contains(source_controller)
        && has_rule(s, of_kind, affected)
}

/// Removes battlefield permanents and graveyard cards that spells or abilities `you` control
/// can't target because of a [`Governed::CantBeTargetedByOpponents`] rule (see [CR 101.2],
/// see [CR 115.1]). Not hexproof, so effects that ignore hexproof do not bypass it. One test
/// while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
#[inline]
pub(crate) fn without_opponent_untargetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    you: Seat,
) -> Bitboard<L::Slot> {
    if t.rules_of(RuleKind::CantBeTargetedByOpponents).is_empty() || objects.is_empty() {
        return objects;
    }
    filter_opponent_untargetable(s, t, objects, you)
}

#[cold]
#[inline(never)]
fn has_rule<L: Layout>(s: &State<L>, of_kind: Rules, player: Seat) -> bool {
    !s.rules_for(player).common(of_kind).is_empty()
}

#[cold]
#[inline(never)]
fn filter_opponent_untargetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut objects: Bitboard<L::Slot>,
    you: Seat,
) -> Bitboard<L::Slot> {
    for (maker, id, controller) in makers(s, t, RuleKind::CantBeTargetedByOpponents) {
        if !s.opponents_of(controller).contains(you) {
            continue;
        }
        let Governed::CantBeTargetedByOpponents(spec) = t.rule(id).what else {
            unreachable!("a CantBeTargetedByOpponents rule");
        };
        let words = s.words_of(maker);
        objects =
            objects.filter(|slot| !matches_targeted_objects(s, t, slot, controller, &words, spec));
        if objects.is_empty() {
            break;
        }
    }
    objects
}

fn matches_targeted_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    words: &Words,
    objects: Objects,
) -> bool {
    if let Objects::All { zone, filter } = objects {
        s.object(slot).zone() == zone && filter.matches(s, t, slot, controller, words)
    } else if let Objects::And(one, other) = objects {
        matches_targeted_objects(s, t, slot, controller, words, *one)
            || matches_targeted_objects(s, t, slot, controller, words, *other)
    } else {
        false
    }
}
