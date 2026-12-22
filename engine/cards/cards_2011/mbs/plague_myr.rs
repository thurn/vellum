// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Myr {2}
//! Artifact Creature — Phyrexian Myr, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft eaffbd31c02d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueMyr
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
