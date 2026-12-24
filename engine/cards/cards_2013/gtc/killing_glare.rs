// Generated from the card store by `just card header`: notes go below the end marker.
//! Killing Glare {X}{B}
//! Instant
//!
//! Destroy target creature with power X or less.
// End of the generated card header.
// Provisional (unread 800ac61e781b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillingGlare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
