// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Crawler {2}
//! Artifact Creature — Construct, 0/1
//!
//! {T}: Add {C}. ({C} represents colorless mana.)
// End of the generated card header.
// Phase draft 1e6c368611e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HedronCrawler
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
