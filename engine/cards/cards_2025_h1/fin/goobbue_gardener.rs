// Generated from the card store by `just card header`: notes go below the end marker.
//! Goobbue Gardener {1}{G}
//! Creature — Plant Beast, 1/3
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft f32ac722f076: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoobbueGardener
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
