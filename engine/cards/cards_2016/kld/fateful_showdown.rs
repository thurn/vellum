// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful Showdown {2}{R}{R}
//! Instant
//!
//! Fateful Showdown deals damage to any target equal to the number of cards in your hand. Discard
//! all the cards in your hand, then draw that many cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FatefulShowdown
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(1, Reference::The(ReferenceNoun::Card))])])
    .card();
