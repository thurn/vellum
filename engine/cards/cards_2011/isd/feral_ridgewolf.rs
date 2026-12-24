// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Ridgewolf {2}{R}
//! Creature — Wolf, 1/2
//!
//! Trample
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread eb32afa7cf3d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralRidgewolf
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
