// Generated from the card store by `just card header`: notes go below the end marker.
//! Opaline Unicorn {3}
//! Artifact Creature — Unicorn, 1/2
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 7e8cdb6ced3c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalineUnicorn
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
