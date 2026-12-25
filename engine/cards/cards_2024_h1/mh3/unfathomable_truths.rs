// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfathomable Truths {4}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Draw three cards and create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this
//! token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::UnfathomableTruths
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        create_tokens(you(), &ELDRAZI_SPAWN, 1),
    ]))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
