// Generated from the card store by `just card header`: notes go below the end marker.
//! Sludge Crawler {B}
//! Creature — Eldrazi Drone, 1/1
//!
//! Devoid (This card has no color.)
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
//! {2}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 521db810b00a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SludgeCrawler
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::INGEST,
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
