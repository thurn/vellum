// Generated from the card store by `just card header`: notes go below the end marker.
//! Djinn of Infinite Deceits {4}{U}{U}
//! Creature — Djinn, 2/7
//!
//! Flying
//! {T}: Exchange control of two target nonlegendary creatures. You can't activate this ability
//! during combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLEGENDARY_CREATURE: Filter = Filter::All(&[
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    creature(),
]);

pub static CARD: CardDef = Printed::DjinnOfInfiniteDeceits
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Not(&Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        }))
        .targeting(&[
            TargetSpec::permanent(NONLEGENDARY_CREATURE),
            TargetSpec::permanent(NONLEGENDARY_CREATURE).distinct(),
        ])
        .effect(&exchange_control(nth_target(0), nth_target(1)))])
    .card();
