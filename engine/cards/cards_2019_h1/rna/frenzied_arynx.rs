// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Arynx {2}{R}{G}
//! Creature — Cat Beast, 3/3
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Trample
//! {4}{R}{G}: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft ebb886fe4b46: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
