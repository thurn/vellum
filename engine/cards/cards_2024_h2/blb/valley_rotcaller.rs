// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Rotcaller {1}{B}
//! Creature — Squirrel Warlock, 1/3
//!
//! Menace
//! Whenever this creature attacks, each opponent loses X life and you gain X life, where X is the
//! number of other Squirrels, Bats, Lizards, and Rats you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The other Squirrels, Bats, Lizards and Rats you control.
const KIN: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Squirrel),
        Filter::Subtype(Subtype::Bat),
        Filter::Subtype(Subtype::Lizard),
        Filter::Subtype(Subtype::Rat),
    ]),
    yours(),
]))));

pub static CARD: CardDef = Printed::ValleyRotcaller
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: KIN,
            },
            Effect::GainLife {
                player: you(),
                amount: KIN,
            },
        ]))])
    .card();
