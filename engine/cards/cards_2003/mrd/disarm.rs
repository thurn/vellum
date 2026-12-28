// Generated from the card store by `just card header`: notes go below the end marker.
//! Disarm {U}
//! Instant
//!
//! Unattach all Equipment from target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disarm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Unattach(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::AttachedTo(&target()),
        ]))))])
    .card();
