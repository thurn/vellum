// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatred {3}{B}{B}
//! Instant
//!
//! As an additional cost to cast this spell, pay X life.
//! Target creature gets +X/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hatred
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .card();
