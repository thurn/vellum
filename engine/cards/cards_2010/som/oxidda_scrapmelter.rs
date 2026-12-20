// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidda Scrapmelter {3}{R}
//! Creature — Beast, 3/3
//!
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Phase draft 0c89ad81c47f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxiddaScrapmelter
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
