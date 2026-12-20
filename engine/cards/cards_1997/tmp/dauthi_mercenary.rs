// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Mercenary {2}{B}
//! Creature — Dauthi Knight Mercenary, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {1}{B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft aee591b975c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiMercenary
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
