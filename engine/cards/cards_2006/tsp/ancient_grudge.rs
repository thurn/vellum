// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Grudge {1}{R}
//! Instant
//!
//! Destroy target artifact.
//! Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread ef0dfc8a9034, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientGrudge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{G}"),
        parts: &[],
    }])
    .card();
