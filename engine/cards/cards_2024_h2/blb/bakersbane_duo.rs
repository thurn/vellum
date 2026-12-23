// Generated from the card store by `just card header`: notes go below the end marker.
//! Bakersbane Duo {1}{G}
//! Creature — Squirrel Raccoon, 2/2
//!
//! When this creature enters, create a Food token.
//! Whenever you expend 4, this creature gets +1/+1 until end of turn. (You expend 4 as you spend
//! your fourth total mana to cast spells during a turn.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::BakersbaneDuo
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&FOOD]);
