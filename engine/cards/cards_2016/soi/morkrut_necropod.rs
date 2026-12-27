// Generated from the card store by `just card header`: notes go below the end marker.
//! Morkrut Necropod {5}{B}
//! Creature — Slug Horror, 7/7
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks or blocks, sacrifice another creature or land.
// End of the generated card header.
// Provisional (unread 2f4a5af71ab2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sacrifice_another(
    you(),
    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
);

pub static CARD: CardDef = Printed::MorkrutNecropod
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
