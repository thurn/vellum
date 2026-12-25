// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Invasion {7}
//! Kindred Sorcery — Eldrazi
//!
//! Create five 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add
//! {C}."
// End of the generated card header.
// Provisional (unread 461f0b3c94b5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::SkitteringInvasion
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELDRAZI_SPAWN, 5))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
