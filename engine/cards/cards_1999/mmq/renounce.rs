// Generated from the card store by `just card header`: notes go below the end marker.
//! Renounce {1}{W}
//! Instant
//!
//! Sacrifice any number of permanents. You gain 2 life for each permanent sacrificed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Renounce
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            choose_any_number(
                you(),
                permanents_controlled_by(&you(), Filter::Any),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
        ]),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::ThatMany),
        },
    ]))])
    .card();
