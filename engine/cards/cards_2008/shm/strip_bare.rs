// Generated from the card store by `just card header`: notes go below the end marker.
//! Strip Bare {W}
//! Instant
//!
//! Destroy all Auras and Equipment attached to target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StripBare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            Filter::AttachedTo(&target()),
        ]))))])
    .card();
