// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Initiate {W}
//! Creature — Cat Citizen, 0/4
//!
//! {4}{G/U}: This creature has base power and toughness 5/5 until end of turn.
// End of the generated card header.
// Phase draft 2cb8d64dbdba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokersInitiate
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G/U}{4}"))).effect(&modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Fixed(5),
                &Amount::Fixed(5),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
