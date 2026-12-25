// Generated from the card store by `just card header`: notes go below the end marker.
//! Razor Hippogriff {3}{W}{W}
//! Creature — Hippogriff, 3/3
//!
//! Flying
//! When this creature enters, return target artifact card from your graveyard to your hand. You
//! gain life equal to that card's mana value.
// End of the generated card header.
// Provisional (unread 50b30ca9122f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorHippogriff
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .card();
