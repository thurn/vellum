// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Power Plant
//! Land — Urza's Power-Plant
//!
//! {T}: Add {C}. If you control an Urza's Mine and an Urza's Tower, add {C}{C} instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Urzas),
            Filter::Subtype(Subtype::Mine),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Urzas),
            Filter::Subtype(Subtype::Tower),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::UrzasPowerPlant
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Colorless,
            Amount::If {
                condition: &BOTH,
                then: &Amount::Fixed(2),
                otherwise: &Amount::Fixed(1),
            },
        )],
    )])
    .card();
