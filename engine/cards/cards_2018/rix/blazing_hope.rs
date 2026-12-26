// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Hope {W}
//! Instant
//!
//! Exile target creature with power greater than or equal to your life total.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingHope
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::stat(
                    Stat::Power,
                    Comparison::AtLeast,
                    StatValue::Amount(&Amount::Life(you())),
                ),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
