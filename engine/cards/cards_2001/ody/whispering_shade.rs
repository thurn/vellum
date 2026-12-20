// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispering Shade {3}{B}
//! Creature — Shade, 1/1
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft ddf2c9bb8be0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
