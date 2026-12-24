// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireborn Knight {R/W}{R/W}{R/W}{R/W}
//! Creature — Human Knight, 2/3
//!
//! Double strike
//! {R/W}{R/W}{R/W}{R/W}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 3ac6b3a8fa57: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebornKnight
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/W}{R/W}{R/W}{R/W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
