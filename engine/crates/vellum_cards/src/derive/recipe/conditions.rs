//! What the condition of an ability or an instruction asks a starting position to have.

use std::cell::RefCell;

use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, Comparison, Condition, Effect, Filter, Objects,
    Players, Taken,
};
use vellum_engine::Zone;

use super::{Place, Recipe};

pub(super) fn conditional_dig_recipes(ability: &Ability, place: Place, recipes: &mut Vec<Recipe>) {
    if place == Place::Hand
        && ability.kind() == AbilityKind::Spell
        && let Behavior::Data(effect) = ability.body()
    {
        let extra_digs = RefCell::new(recipes);
        effect.any(&|instruction| {
            if let Effect::Dig {
                take: Taken::PutIf { condition, .. },
                ..
            } = *instruction
            {
                extra_digs
                    .borrow_mut()
                    .push(Recipe::DigWithGraveyard(condition));
            }
            false
        });
    }
}

/// What the defending player must control for the ability's ban on attacking not to apply:
/// "unless defending player controls an Island".
pub(super) fn needed_of_the_defender(ability: &Ability) -> Option<Filter> {
    if let Some(Condition::Not(Condition::Compare(
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: Players::DefendingPlayer,
            filter,
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))) = ability.condition()
    {
        Some(*filter)
    } else {
        None
    }
}

pub(super) fn small_hand(condition: &Condition) -> Option<u8> {
    let Condition::Compare(
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Hand,
            players: Players::You,
            filter: Filter::Any,
        }),
        comparison,
        Amount::Fixed(count),
    ) = *condition
    else {
        return None;
    };
    match comparison {
        Comparison::AtMost => Some(count),
        Comparison::LessThan => count.checked_sub(1),
        _ => None,
    }
}
