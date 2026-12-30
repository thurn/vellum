// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyber Conversion {U}{U}
//! Instant
//!
//! Turn target creature face down. It's a 2/2 Cyberman artifact creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyberConversion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::TurnFaceDownAs(
                target(),
                FaceDownWay::TypedArtifactCreature(Subtype::Cyberman),
            ),
        )))])
    .card();
