// Generated from the card store by `just card header`: notes go below the end marker.
//! Daemogoth Titan {B/G}{B/G}{B/G}{B/G}
//! Creature — Demon, 11/10
//!
//! Whenever this creature attacks or blocks, sacrifice a creature.
// End of the generated card header.
// Provisional (unread 198f9da4f833, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1);

pub static CARD: CardDef = Printed::DaemogothTitan
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
