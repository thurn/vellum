// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake-Skull Cameo {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Phase draft 03ad7faa96a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeSkullCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_0110,
        amount: 1,
    })])
    .card();
