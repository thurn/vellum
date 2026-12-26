// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrasta, Tempest's Roar {10}{G}{G}
//! Legendary Creature — Dinosaur, 7/7
//!
//! This spell costs {3} less to cast for each other spell cast this turn.
//! Trample, haste
//! Trample over planeswalkers (This creature can deal excess combat damage to the controller of the
//! planeswalker it's attacking.)
//! Thrasta has hexproof as long as it entered this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other" is every spell counted as the cost is found: this one is counted as it becomes cast.
const EACH_OTHER_SPELL: Amount = Amount::SpellsCast(Players::EachPlayer);

pub static CARD: CardDef = Printed::ThrastaTempestsRoar
    .keywords(
        Keywords::TRAMPLE
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE_OVER_PLANESWALKERS),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Times(3, &EACH_OTHER_SPELL)),
        ))
        .on_the_stack(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::EnteredThisTurn(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
