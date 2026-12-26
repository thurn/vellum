// Generated from the card store by `just card header`: notes go below the end marker.
//! Unleash Fury {1}{R}
//! Instant
//!
//! Double the power of target creature until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnleashFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        // CR 701.10c: a power below 0 gets -X/-0, X being how far below. An amount is never
        // negative, so each change does nothing when the other applies.
        .effect(&modify(
            target(),
            &[
                Modification::plus_pt_by(&Amount::Power(target()), &Amount::Fixed(0)),
                Modification::minus_pt_by(
                    &Amount::Difference(&Amount::Fixed(0), &Amount::Power(target())),
                    &Amount::Fixed(0),
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
