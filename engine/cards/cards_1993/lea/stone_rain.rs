// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Rain {2}{R}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Phase draft f449eb60409f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneRain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
