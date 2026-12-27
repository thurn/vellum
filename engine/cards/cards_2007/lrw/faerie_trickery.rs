// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Trickery {1}{U}{U}
//! Kindred Instant — Faerie
//!
//! Counter target non-Faerie spell. If that spell is countered this way, exile it instead of
//! putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieTrickery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Subtype(Subtype::Faerie)),
        ))
        .effect(&counter_and_exile(target()))])
    .card();
