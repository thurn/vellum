// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Golem {3}
//! Artifact Creature — Golem, 2/3
//!
//! Whenever this creature attacks or blocks, each player draws a card.
// End of the generated card header.
// Phase draft 9aeb20eb161b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = draw(each_player(), 1);

pub static CARD: CardDef = Printed::HowlingGolem
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
