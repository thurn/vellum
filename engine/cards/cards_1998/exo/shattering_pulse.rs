// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattering Pulse {1}{R}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Destroy target artifact.
// End of the generated card header.
// Provisional (unread 102702aecdbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteringPulse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
