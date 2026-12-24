// Generated from the card store by `just card header`: notes go below the end marker.
//! Assassinate {2}{B}
//! Sorcery
//!
//! Destroy target tapped creature.
// End of the generated card header.
// Provisional (unread 6fb24a921e1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Assassinate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
