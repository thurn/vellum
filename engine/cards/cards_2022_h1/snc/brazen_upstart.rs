// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Upstart {R}{G}{W}
//! Creature — Elf Shaman, 4/2
//!
//! Vigilance
//! When this creature dies, look at the top five cards of your library. You may reveal a creature
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (unread aa414fef06c2, rulings, ui): `just set debt` says what is left to settle.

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
