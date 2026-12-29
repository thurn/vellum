// Generated from the card store by `just card header`: notes go below the end marker.
//! Curtains' Call {5}{B}
//! Instant
//!
//! Undaunted (This spell costs {1} less to cast for each opponent.)
//! Destroy two target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurtainsCall
    .abilities(&[
        Ability::undaunted(),
        Ability::spell()
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&destroy(target())),
    ])
    .card();
