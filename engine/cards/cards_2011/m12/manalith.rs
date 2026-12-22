// Generated from the card store by `just card header`: notes go below the end marker.
//! Manalith {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 3753f8f68b8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manalith
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
