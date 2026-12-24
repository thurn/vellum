// Generated from the card store by `just card header`: notes go below the end marker.
//! Terashi's Cry {3}{W}
//! Sorcery — Arcane
//!
//! Tap up to three target creatures.
// End of the generated card header.
// Provisional (unread d2e1eca827ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerashisCry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
