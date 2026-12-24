// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Initiate {W}
//! Creature — Cat Citizen, 0/4
//!
//! {4}{G/U}: This creature has base power and toughness 5/5 until end of turn.
// End of the generated card header.
// Provisional (unread 2cb8d64dbdba, rulings, ui): `just set debt` says what is left to settle.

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
