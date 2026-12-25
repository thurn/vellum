// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Loreweaver {1}{W}
//! Creature — Fox Cleric, 2/1
//!
//! {1}{W}: This creature gets +0/+X until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread 4c8b61864e6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsuneLoreweaver
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Fixed(0),
                &Amount::Count(&hand_of(&Players::You)),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
