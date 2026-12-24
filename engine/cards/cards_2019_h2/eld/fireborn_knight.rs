// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireborn Knight {R/W}{R/W}{R/W}{R/W}
//! Creature — Human Knight, 2/3
//!
//! Double strike
//! {R/W}{R/W}{R/W}{R/W}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 3ac6b3a8fa57, rulings, ui): `just set debt` says what is left to settle.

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
