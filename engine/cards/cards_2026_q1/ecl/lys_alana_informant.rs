// Generated from the card store by `just card header`: notes go below the end marker.
//! Lys Alana Informant {1}{G}
//! Creature — Elf Scout, 3/1
//!
//! When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
// End of the generated card header.
// Phase draft ed05ff9ec4ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = surveil(you(), 1);

pub static CARD: CardDef = Printed::LysAlanaInformant
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
