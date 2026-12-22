// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaden Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft 3b6d80c61a53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadenMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
