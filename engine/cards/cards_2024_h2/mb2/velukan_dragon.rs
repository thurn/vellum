// Generated from the card store by `just card header`: notes go below the end marker.
//! Velukan Dragon {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Whenever this creature attacks or blocks, roll a six-sided die. This creature gets +X/+0 until
//! end of turn, where X is the result minus 1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROLL_BOOST: Effect = sequence(&[
    Effect::roll_d(6, &[]),
    modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Difference(&Amount::ThatMany, &Amount::Fixed(1)),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::VelukanDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&ROLL_BOOST),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&ROLL_BOOST)
            .in_paragraph_before(),
    ])
    .card();
