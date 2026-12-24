// Generated from the card store by `just card header`: notes go below the end marker.
//! Excoriate {3}{W}
//! Sorcery
//!
//! Exile target tapped creature.
// End of the generated card header.
// Provisional (unread 0f20398d56aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excoriate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&exile(target()))])
    .card();
