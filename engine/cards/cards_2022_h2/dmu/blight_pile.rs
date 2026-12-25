// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Pile {1}{B}
//! Creature — Phyrexian, 3/3
//!
//! Defender
//! {2}{B}, {T}: Each opponent loses X life, where X is the number of creatures with defender you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightPile
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .where_x()
            .effect(&Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::DEFENDER),
                ]))),
            }),
    ])
    .card();
