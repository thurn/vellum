// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonded Fetch {2}{U}
//! Creature — Homunculus, 0/2
//!
//! Defender, haste
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 8d1694965340: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondedFetch
    .keywords(Keywords::DEFENDER.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
    ])
    .card();
