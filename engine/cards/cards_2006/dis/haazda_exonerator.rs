// Generated from the card store by `just card header`: notes go below the end marker.
//! Haazda Exonerator {W}
//! Creature — Human Cleric, 1/1
//!
//! {T}, Sacrifice this creature: Destroy target Aura.
// End of the generated card header.
// Provisional (unread a69fb06b889c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaazdaExonerator
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Aura),
        ))
        .effect(&destroy(target()))])
    .card();
