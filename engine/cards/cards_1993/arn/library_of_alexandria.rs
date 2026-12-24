// Generated from the card store by `just card header`: notes go below the end marker.
//! Library of Alexandria
//! Land
//!
//! {T}: Add {C}.
//! {T}: Draw a card. Activate only if you have exactly seven cards in hand.
// End of the generated card header.
// Provisional (unread 6a63b6b6db41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LibraryOfAlexandria
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(7),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
