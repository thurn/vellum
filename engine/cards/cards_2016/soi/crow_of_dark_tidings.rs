// Generated from the card store by `just card header`: notes go below the end marker.
//! Crow of Dark Tidings {2}{B}
//! Creature — Zombie Bird, 2/1
//!
//! Flying
//! When this creature enters or dies, mill two cards. (Put the top two cards of your library into
//! your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = mill(you(), 2);

pub static CARD: CardDef = Printed::CrowOfDarkTidings
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
