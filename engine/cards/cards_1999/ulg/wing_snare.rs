// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Snare {2}{G}
//! Sorcery
//!
//! Destroy target creature with flying.
// End of the generated card header.
// Phase draft f16e07ba7774: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
