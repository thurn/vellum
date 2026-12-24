// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush {R}
//! Instant
//!
//! Destroy target noncreature artifact.
// End of the generated card header.
// Provisional (unread 310daedad4f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
