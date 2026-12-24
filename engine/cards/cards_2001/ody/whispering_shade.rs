// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispering Shade {3}{B}
//! Creature — Shade, 1/1
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ddf2c9bb8be0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperingShade
    .keywords(Keywords::SWAMPWALK)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
