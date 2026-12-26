// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwarming Redemption {2}{R}{W}
//! Instant
//!
//! Discard all the cards in your hand, then draw that many cards plus one. You gain life equal to
//! the number of cards in your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartwarmingRedemption
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::Draw {
            player: you(),
            count: Amount::Plus(1, &Amount::ThatMany),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&hand_of(&Players::You)),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();
