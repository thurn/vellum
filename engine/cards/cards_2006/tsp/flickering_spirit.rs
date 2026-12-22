// Generated from the card store by `just card header`: notes go below the end marker.
//! Flickering Spirit {3}{W}
//! Creature — Spirit, 2/2
//!
//! Flying
//! {3}{W}: Exile this creature, then return it to the battlefield under its owner's control.
// End of the generated card header.
// Phase draft 8539e434179a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::FlickeringSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&sequence(&[
            exile(this()),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: None,
            }),
        ])),
    ])
    .card();
