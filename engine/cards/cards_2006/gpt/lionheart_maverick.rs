// Generated from the card store by `just card header`: notes go below the end marker.
//! Lionheart Maverick {W}
//! Creature — Human Knight, 1/1
//!
//! Vigilance
//! {4}{W}: This creature gets +1/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 6b661ffa1907, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LionheartMaverick
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
