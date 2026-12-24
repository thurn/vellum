// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Tears {1}{B}{B}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Provisional (unread 07ae12779faf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfTears
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
