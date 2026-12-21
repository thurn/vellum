// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn's Pilgrim {G}
//! Creature — Human Monk, 1/1
//!
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft c3a6dd0043c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvacynsPilgrim
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();
