// Generated from the card store by `just card header`: notes go below the end marker.
//! Reknit {1}{G/W}
//! Instant
//!
//! Regenerate target permanent.
// End of the generated card header.

use crate::prelude::*;

/// Implemented for generated scenarios that put a regeneration shield on a permanent that is no
/// creature, such as an Equipment, an enchantment or a land, ahead of a destroy effect.
pub static CARD: CardDef = Printed::Reknit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&regenerate(target()))])
    .card();
