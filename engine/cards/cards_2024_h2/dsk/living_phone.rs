// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Phone {2}{W}
//! Artifact Creature — Toy, 2/1
//!
//! When this creature dies, look at the top five cards of your library. You may reveal a creature
//! card with power 2 or less from among them and put it into your hand. Put the rest on the bottom
//! of your library in a random order.
// End of the generated card header.
// Phase draft a3ed0c890f93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingPhone
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_most(2),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
