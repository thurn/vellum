// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Salt {4}{R}{R}
//! Sorcery
//!
//! Destroy two target lands.
// End of the generated card header.
// Provisional (unread 6b8860afa14d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfSalt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
