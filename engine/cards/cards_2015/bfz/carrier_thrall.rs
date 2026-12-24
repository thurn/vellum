// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrier Thrall {1}{B}
//! Creature — Vampire, 2/1
//!
//! When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice
//! this token: Add {C}."
// End of the generated card header.
// Provisional (unread dce2b7012c16, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::CarrierThrall
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &ELDRAZI_SCION,
        1,
    ))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
