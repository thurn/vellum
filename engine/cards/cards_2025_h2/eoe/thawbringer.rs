// Generated from the card store by `just card header`: notes go below the end marker.
//! Thawbringer {2}{G}
//! Creature — Insect Scout, 4/2
//!
//! When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SURVEIL_ONE: Effect = surveil(you(), 1);

pub static CARD: CardDef = Printed::Thawbringer
    .abilities(&[
        when_enters(&SURVEIL_ONE),
        Ability::triggered(&Trigger::DIES)
            .effect(&SURVEIL_ONE)
            .in_paragraph_before(),
    ])
    .card();
