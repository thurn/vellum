// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeance {3}{W}
//! Sorcery
//!
//! Destroy target tapped creature.
// End of the generated card header.
// Provisional (unread 4cecf8cec03c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vengeance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
