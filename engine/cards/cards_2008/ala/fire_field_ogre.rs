// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire-Field Ogre {1}{U}{B}{R}
//! Creature — Ogre Mutant, 4/2
//!
//! First strike
//! Unearth {U}{B}{R} ({U}{B}{R}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 07fc43fa0e93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireFieldOgre
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::unearth(mana("{U}{B}{R}"), 1),
        Ability::unearth_exile(),
    ])
    .card();
