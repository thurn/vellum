// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Library {G}{G}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Add {C}.
//! {T}: Draw a card. Activate only if you have exactly seven cards in hand.
// End of the generated card header.
// Provisional (unread 8c670c5f5e2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheLibrary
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
