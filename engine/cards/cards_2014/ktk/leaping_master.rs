// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaping Master {1}{R}
//! Creature — Human Monk, 2/1
//!
//! {2}{W}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 4460829386f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeapingMaster
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
