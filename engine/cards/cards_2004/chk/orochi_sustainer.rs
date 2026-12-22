// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Sustainer {1}{G}
//! Creature — Snake Shaman, 1/2
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 4725c8e31150: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrochiSustainer
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
