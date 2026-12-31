// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverse Polarity {W}{W}
//! Instant
//!
//! You gain X life, where X is twice the damage dealt to you so far this turn by artifacts.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReversePolarity
    .abilities(&[Ability::spell()
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Tally(
                    you(),
                    Tally::DamageTakenFrom(&Filter::Types(Types::ARTIFACT)),
                    Span::ThisTurn,
                ),
            ),
        })
        .where_x()])
    .card();
