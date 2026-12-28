//! Whether the condition of a static ability that makes a rule change for its own permanent
//! holds, and which ability of the permanent makes it (see [CR 604.1]): "Static abilities do
//! something all the time rather than being activated or triggered."
//!
//! Implements: none. Reads the conditions of the rule changes its parent asks about.
//!
//! [CR 604.1]: https://yawgatog.com/resources/magic-rules/#R6041

use vellum_card::{Amount, Comparison, Condition, Filter, Objects, Players};

use crate::card::{Ability, AbilityKind, ObjectAbility};
use crate::ids::Seat;
use crate::interpret;
use crate::layout::Layout;
use crate::state::{RuleId, State};
use crate::table::GameTable;

/// Whether the condition of the static ability of the permanent in `slot` that makes the
/// rule change `id` for its own permanent holds, or it has none.
pub(in crate::continuous) fn own_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
) -> bool {
    own_condition_holds_against(s, t, slot, id, None)
}

/// [`own_condition_holds`] with `attacked`, if given, as the defending player that the
/// condition names, for a ban on attacking that is asked about each player the creature could
/// attack (see CR 508.1c).
pub(in crate::continuous) fn own_condition_holds_against<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
    attacked: Option<Seat>,
) -> bool {
    // Most conditions are read of the permanent, by the rule change's number; any other is
    // read in a scene, for the ability that has it.
    let holds = if t.rule_conditions_differ(id) {
        any_maker_holds(s, t, slot, id, attacked)
    } else {
        match t.rule_condition(id) {
            None => true,
            Some(condition) => interpret::without_a_scene(s, slot, condition)
                .unwrap_or_else(|| in_a_scene(s, t, slot, id, attacked)),
        }
    };
    #[cfg(debug_assertions)]
    if holds && let Some((_, ability)) = maker_of(s, t, slot, id) {
        crate::coverage::hit(ability);
    }
    holds
}

/// Whether the condition of any static ability of the permanent in `slot` that makes the
/// rule change `id` holds, or one of them has none: for a rule change that abilities with
/// different conditions make ([`GameTable::rule_conditions_differ`]). Each ability applies
/// on its own condition (see [CR 604.2]): "Static abilities create continuous effects, some
/// of which are prevention effects or replacement effects. These effects are active as long
/// as the permanent with the ability remains on the battlefield and has the ability".
///
/// [CR 604.2]: https://yawgatog.com/resources/magic-rules/#R6042
#[cold]
#[inline(never)]
pub(in crate::continuous) fn any_maker_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
    attacked: Option<Seat>,
) -> bool {
    let rule = t.rule(id);
    s.abilities(t, slot).any(|(index, ability)| {
        ability.kind() == AbilityKind::Static
            && ability
                .rule()
                .is_some_and(|named| std::ptr::eq(named, rule))
            && ability.condition().is_none_or(|c| {
                interpret::without_a_scene(s, slot, c).unwrap_or_else(|| {
                    interpret::static_condition_holds_against(s, t, slot, index, ability, attacked)
                })
            })
    })
}

/// The static ability of the permanent in `slot` that makes the rule change `id`, and its
/// place among the permanent's abilities: one of the face that is up, of a card under a merged
/// permanent, or granted to it ([`State::abilities`]).
pub(crate) fn maker_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
) -> Option<(ObjectAbility, &'static Ability)> {
    let rule = t.rule(id);
    s.abilities(t, slot).find_map(|(index, ability)| {
        let makes = ability.kind() == AbilityKind::Static
            && ability
                .rule()
                .is_some_and(|named| std::ptr::eq(named, rule));
        makes.then_some((index, ability))
    })
}

/// Whether the condition of the static ability of the permanent in `slot` that makes the
/// rule change `id` holds, read in a scene.
#[cold]
pub(in crate::continuous) fn in_a_scene<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
    attacked: Option<Seat>,
) -> bool {
    maker_of(s, t, slot, id).is_some_and(|(index, ability)| {
        interpret::static_condition_holds_against(s, t, slot, index, ability, attacked)
    })
}

/// The one subtype a permanent the defending player controls must have for the creature to attack
/// them, as "This creature can't attack unless defending player controls an Island." says, or
/// `None` for a ban with another condition or with none, or one that abilities with different
/// conditions make.
pub(super) fn defender_needs(t: &GameTable, id: RuleId) -> Option<vellum_card::SubtypeWord> {
    if t.rule_conditions_differ(id) {
        return None;
    }
    let Some(Condition::Not(Condition::Compare(
        Amount::Count(Objects::InZoneOf {
            zone: vellum_card::Zone::Battlefield,
            players: Players::DefendingPlayer,
            filter: Filter::SubtypeWord(word),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))) = t.rule_condition(id)
    else {
        return None;
    };
    Some(*word)
}
