// Generated from the card store by `just card header`: notes go below the end marker.
//! Unified Strike {W}
//! Instant
//!
//! Exile target attacking creature if its power is less than or equal to the number of Soldiers on
//! the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnifiedStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Count(&permanents(Filter::Subtype(Subtype::Soldier))),
            ),
            &exile(target()),
        ))])
    .card();
