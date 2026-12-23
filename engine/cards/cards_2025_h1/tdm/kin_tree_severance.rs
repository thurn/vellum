// Generated from the card store by `just card header`: notes go below the end marker.
//! Kin-Tree Severance {2/W}{2/B}{2/G}
//! Instant
//!
//! Exile target permanent with mana value 3 or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinTreeSeverance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            mana_value_at_least(3),
        ))
        .effect(&exile(target()))])
    .card();
