// Generated from the card store by `just card header`: notes go below the end marker.
//! Fulgent Distraction {2}{W}
//! Instant
//!
//! Choose two target creatures. Tap those creatures, then unattach all Equipment from them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FulgentDistraction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::Unattach(permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&target()),
            ]))),
        ]))])
    .card();
