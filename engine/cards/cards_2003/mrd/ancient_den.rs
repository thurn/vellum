// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Den
//! Artifact Land
//!
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft bbfc93a9c946: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientDen
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();
