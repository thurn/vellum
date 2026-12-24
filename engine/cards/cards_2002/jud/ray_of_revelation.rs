// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Revelation {1}{W}
//! Instant
//!
//! Destroy target enchantment.
//! Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 53df751fa1d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RayOfRevelation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{G}"),
        parts: &[],
    }])
    .card();
