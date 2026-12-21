// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft f9241f3739be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
