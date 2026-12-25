// Generated from the card store by `just card header`: notes go below the end marker.
//! War Report {3}{W}
//! Instant
//!
//! You gain life equal to the number of creatures on the battlefield plus the number of artifacts
//! on the battlefield.
// End of the generated card header.
// Provisional (unread 5ee3c79971a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarReport
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Sum(
            &Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
            &Amount::Count(&permanents(Filter::Types(Types::ARTIFACT))),
        ),
    })])
    .card();
