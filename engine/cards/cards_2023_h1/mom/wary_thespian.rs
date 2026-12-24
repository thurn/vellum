// Generated from the card store by `just card header`: notes go below the end marker.
//! Wary Thespian {1}{G}
//! Creature — Cat Druid, 3/1
//!
//! When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = surveil(you(), 1);

pub static CARD: CardDef = Printed::WaryThespian
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
