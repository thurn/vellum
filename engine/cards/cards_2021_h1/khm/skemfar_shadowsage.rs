// Generated from the card store by `just card header`: notes go below the end marker.
//! Skemfar Shadowsage {3}{B}
//! Creature — Elf Cleric, 2/5
//!
//! When this creature enters, choose one —
//! • Each opponent loses X life, where X is the greatest number of creatures you control that have
//! a creature type in common.
//! • You gain X life, where X is the greatest number of creatures you control that have a creature
//! type in common.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHARED: Amount = Amount::GreatestSharingCreatureType(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SkemfarShadowsage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::LoseLife {
                    player: each_opponent(),
                    amount: SHARED,
                },
                &[],
            ),
            Mode::new(
                &Effect::GainLife {
                    player: you(),
                    amount: SHARED,
                },
                &[],
            ),
        ]))
        .where_x()])
    .card();
