// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Worker {3}
//! Artifact Creature — Assembly-Worker, 1/3
//!
//! Reach
//! {T}: Add {C}. If you control creatures named Mine Worker and Power Plant Worker, add {C}{C}{C}
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH_WORKERS: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Named("Mine Worker"),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Named("Power Plant Worker"),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::TowerWorker
    .keywords(Keywords::REACH)
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Colorless,
            Amount::If {
                condition: &BOTH_WORKERS,
                then: &Amount::Fixed(3),
                otherwise: &Amount::Fixed(1),
            },
        )],
    )])
    .card();
