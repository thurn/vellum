// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Revelation {1}{W}
//! Instant
//!
//! Destroy target enchantment.
//! Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 53df751fa1d4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
