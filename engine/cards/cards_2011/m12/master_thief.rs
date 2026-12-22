// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Thief {2}{U}{U}
//! Creature — Human Rogue, 2/2
//!
//! When this creature enters, gain control of target artifact for as long as you control this
//! creature.
// End of the generated card header.
// Phase draft 48e3845d6856: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterThief
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .card();
