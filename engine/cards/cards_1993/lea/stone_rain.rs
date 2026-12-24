// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Rain {2}{R}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Provisional (unread f449eb60409f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneRain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
