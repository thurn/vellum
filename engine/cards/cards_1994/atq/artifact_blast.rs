// Generated from the card store by `just card header`: notes go below the end marker.
//! Artifact Blast {R}
//! Instant
//!
//! Counter target artifact spell.
// End of the generated card header.
// Provisional (unread 8dc4b41d8dd4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtifactBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&counter(target()))])
    .card();
