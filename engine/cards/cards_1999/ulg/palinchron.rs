// Generated from the card store by `just card header`: notes go below the end marker.
//! Palinchron {5}{U}{U}
//! Creature — Illusion, 4/5
//!
//! Flying
//! When this creature enters, untap up to seven lands.
//! {2}{U}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 70a3fbdfe444, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Palinchron
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&untap_up_to(
            you(),
            7,
            permanents(Filter::Types(Types::LAND)),
        )),
        Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
