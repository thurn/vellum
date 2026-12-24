// Generated from the card store by `just card header`: notes go below the end marker.
//! Bucky Barnes, Eager Ally {1}{W}
//! Legendary Creature — Human Soldier Hero, 2/2
//!
//! Vigilance
//! When Bucky Barnes dies, look at the top four cards of your library. You may reveal an Equipment,
//! Hero, or Soldier card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread b6406c813c6d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuckyBarnesEagerAlly
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Subtype(Subtype::Hero),
            Filter::Subtype(Subtype::Soldier),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
