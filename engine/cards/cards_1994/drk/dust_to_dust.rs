// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust to Dust {1}{W}{W}
//! Sorcery
//!
//! Exile two target artifacts.
// End of the generated card header.
// Provisional (unread bee0512f97a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustToDust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&exile(target()))])
    .card();
