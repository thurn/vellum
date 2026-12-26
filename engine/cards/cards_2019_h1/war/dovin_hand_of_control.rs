// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin, Hand of Control {2}{W/U}
//! Legendary Planeswalker — Dovin, loyalty 5
//!
//! Artifact, instant, and sorcery spells your opponents cast cost {1} more to cast.
//! −1: Until your next turn, prevent all damage that would be dealt to and dealt by target
//! permanent an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DovinHandOfControl
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Types(Types::ARTIFACT.union(Types::INSTANT.union(Types::SORCERY))),
            SpellCost::More(1),
        )),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::permanent(Filter::Whose(
                &Players::EachOpponent,
            )))
            .effect(&prevent_all_damage_until_your_next_turn(
                Recipients::Permanents(target()),
                PreventSide::ToAndBy,
            )),
    ])
    .card();
