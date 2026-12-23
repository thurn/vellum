// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Upstart {R}{G}{W}
//! Creature — Elf Shaman, 4/2
//!
//! Vigilance
//! When this creature dies, look at the top five cards of your library. You may reveal a creature
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Phase draft aa414fef06c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrazenUpstart
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
        LibraryOrder::Random,
    ))])
    .card();
