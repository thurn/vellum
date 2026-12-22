// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Library {G}{G}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Add {C}.
//! {T}: Draw a card. Activate only if you have exactly seven cards in hand.
// End of the generated card header.
// Phase draft 8c670c5f5e2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
