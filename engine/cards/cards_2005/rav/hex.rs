// Generated from the card store by `just card header`: notes go below the end marker.
//! Hex {4}{B}{B}
//! Sorcery
//!
//! Destroy six target creatures.
// End of the generated card header.
// Provisional (unread d46e1bdb7327, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hex
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            6,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&destroy(target()))])
    .card();
