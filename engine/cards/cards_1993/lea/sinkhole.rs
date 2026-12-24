// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinkhole {B}{B}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Provisional (unread fb6dd37286f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sinkhole
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
