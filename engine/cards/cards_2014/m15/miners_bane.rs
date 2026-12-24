// Generated from the card store by `just card header`: notes go below the end marker.
//! Miner's Bane {4}{R}{R}
//! Creature — Elemental, 6/3
//!
//! {2}{R}: This creature gets +1/+0 and gains trample until end of turn. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread f581ccc02f41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinersBane
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
