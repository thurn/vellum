// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Arynx {2}{R}{G}
//! Creature — Cat Beast, 3/3
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Trample
//! {4}{R}{G}: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread ebb886fe4b46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedArynx
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::riot(),
        Ability::activated(Cost::mana(mana("{4}{R}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
