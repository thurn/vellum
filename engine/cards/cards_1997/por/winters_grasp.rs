// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter's Grasp {1}{G}{G}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Provisional (unread 27c085997730, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WintersGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
