// Generated from the card store by `just card header`: notes go below the end marker.
//! Clear a Path {R}
//! Sorcery
//!
//! Destroy target creature with defender.
// End of the generated card header.
// Phase draft 801e542b0de5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClearAPath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
