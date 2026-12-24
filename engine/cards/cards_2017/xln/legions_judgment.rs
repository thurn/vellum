// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion's Judgment {2}{W}
//! Sorcery
//!
//! Destroy target creature with power 4 or greater.
// End of the generated card header.
// Provisional (unread acd1e6752102, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionsJudgment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&destroy(target()))])
    .card();
