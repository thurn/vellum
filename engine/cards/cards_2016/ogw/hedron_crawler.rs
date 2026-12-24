// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Crawler {2}
//! Artifact Creature — Construct, 0/1
//!
//! {T}: Add {C}. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 1e6c368611e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HedronCrawler
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
