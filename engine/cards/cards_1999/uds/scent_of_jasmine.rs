// Generated from the card store by `just card header`: notes go below the end marker.
//! Scent of Jasmine {W}
//! Instant
//!
//! Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScentOfJasmine
    .abilities(&[Ability::spell()
        .effect(&sequence(&[
        Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
            filter: Filter::Colors(Colors::WHITE),
        }),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::ThatMany),
        },
    ]))])
    .card();
