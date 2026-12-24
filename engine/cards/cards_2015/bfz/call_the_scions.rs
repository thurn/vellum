// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Scions {2}{G}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Create two 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add
//! {C}."
// End of the generated card header.
// Provisional (unread 14a89a801acf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::CallTheScions
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELDRAZI_SCION, 2))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
