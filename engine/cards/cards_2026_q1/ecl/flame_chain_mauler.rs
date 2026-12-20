// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame-Chain Mauler {1}{R}
//! Creature — Elemental Warrior, 2/2
//!
//! {1}{R}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except
//! by two or more creatures.)
// End of the generated card header.
// Phase draft 879c9ae4fe5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameChainMauler
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
