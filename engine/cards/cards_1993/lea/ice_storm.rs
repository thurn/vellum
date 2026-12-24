// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Storm {2}{G}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Provisional (unread ef4d518ad889, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
