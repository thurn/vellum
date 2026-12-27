//! Opponent-controlled rule restrictions: search prevention, discard/sacrifice prevention, and
//! opponent targeting restrictions on battlefield permanents and graveyard cards.
//!
//! Implements: none. Reads rule changes for opponent search, discard, sacrifice, and targeting.

use vellum_card::{Colors, Governed, Objects, Types};

use super::{GameTable, Layout, RuleKind, Rules, Seat, State, makers};
use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::filter::{self, Evaluate};
use crate::table::Capability;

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

/// Removes battlefield permanents and graveyard cards that the spell or ability `you` control
/// can't target because of a [`Governed::CantBeTargetedByOpponents`] rule, if it is an ability a
/// [`Governed::CantTargetWithAbilities`] rule, or if it is a spell a
/// [`Governed::CantBeTargetedByOpponentsSpells`] rule. `spell` gives the colors and card types of
/// a spell or a copy of one, and `None` for an ability (see [CR 101.2], see [CR 115.1]). Targets are
/// chosen, changed and checked again through this, so a permanent that comes under such a rule
/// is an illegal target from then on (see [CR 608.2b]). Not hexproof, so effects that ignore
/// hexproof do not bypass it. One test while no card of the game says one.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[inline]
pub(crate) fn without_untargetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    you: Seat,
    spell: &dyn Fn() -> Option<(Colors, Types)>,
) -> Bitboard<L::Slot> {
    if t.rules_of(RuleKind::CantBeTargeted).is_empty() || objects.is_empty() {
        return objects;
    }
    filter_untargetable(s, t, objects, you, spell)
}

/// Whether a rule of the game may ask for the colors and card types of a copy of a spell as its
/// targets are chosen: hexproof from a quality, or
/// [`Governed::CantBeTargetedByOpponentsSpells`].
#[inline]
pub(crate) fn asks_what_targets(t: &GameTable) -> bool {
    t.can(Capability::Hexproof) || !t.rules_of(RuleKind::CantBeTargeted).is_empty()
}

#[cold]
#[inline(never)]
fn has_rule<L: Layout>(s: &State<L>, of_kind: Rules, player: Seat) -> bool {
    !s.rules_for(player).common(of_kind).is_empty()
}

#[cold]
#[inline(never)]
fn filter_untargetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut objects: Bitboard<L::Slot>,
    you: Seat,
    spell: &dyn Fn() -> Option<(Colors, Types)>,
) -> Bitboard<L::Slot> {
    let spell = spell();
    for (maker, id, controller) in makers(s, t, RuleKind::CantBeTargeted) {
        let rule = t.rule(id);
        let (spec, stopped) = if let Governed::CantTargetWithAbilities(spec) = rule.what {
            let stopped = spell.is_none() && filter::is_for(&rule.players, you, controller);
            (spec, stopped)
        } else if let Governed::CantBeTargetedByOpponents(spec) = rule.what {
            (spec, s.opponents_of(controller).contains(you))
        } else if let Governed::CantBeTargetedByOpponentsSpells { objects, spells } = rule.what {
            let stopped = s.opponents_of(controller).contains(you)
                && spell.is_some_and(|(colors, types)| {
                    let accepted = spells.accepts_qualities(colors, types, &s.words_of(maker));
                    accepted.expect("a filter of colors and types, as its check asks")
                });
            (objects, stopped)
        } else {
            unreachable!("a rule about what can't be targeted");
        };
        if !stopped {
            continue;
        }
        let words = s.words_of(maker);
        objects = objects
            .filter(|slot| !matches_targeted_objects(s, t, slot, maker, controller, &words, spec));
        if objects.is_empty() {
            break;
        }
    }
    objects
}

/// Whether `objects`, said by `maker`, which `controller` controls, names the object in `slot`.
fn matches_targeted_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    maker: L::Slot,
    controller: Seat,
    words: &Words,
    objects: Objects,
) -> bool {
    if let Objects::All { zone, filter } = objects {
        s.object(slot).zone() == zone && filter.matches(s, t, slot, controller, words)
    } else if let Objects::And(one, other) = objects {
        [one, other]
            .into_iter()
            .any(|&objects| matches_targeted_objects(s, t, slot, maker, controller, words, objects))
    } else {
        objects == Objects::This && slot == maker
    }
}
