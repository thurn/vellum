// Generated from the card store by `just card header`: notes go below the end marker.
//! Firehoof Cavalry {W}
//! Creature — Human Berserker, 1/1
//!
//! {3}{R}: This creature gets +2/+0 and gains trample until end of turn.
// End of the generated card header.
// Phase draft e7c852b2b516: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirehoofCavalry
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
