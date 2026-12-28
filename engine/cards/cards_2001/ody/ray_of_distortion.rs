// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Distortion {3}{W}
//! Instant
//!
//! Destroy target artifact or enchantment.
//! Flashback {4}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RayOfDistortion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{W}{W}"),
        parts: &[],
    }])
    .card();
