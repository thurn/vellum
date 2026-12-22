// Generated from the card store by `just card header`: notes go below the end marker.
//! Rappelling Scouts {2}{W}{W}
//! Creature — Human Rebel Scout, 1/4
//!
//! Flying
//! {2}{W}: This creature gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Phase draft 7d3a4d1935ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RappellingScouts
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
