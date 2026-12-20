// Generated from the card store by `just card header`: notes go below the end marker.
//! Haystack {1}{W}
//! Artifact
//!
//! {2}, {T}: Target creature you control phases out. (Treat it and anything attached to it as
//! though they don't exist until your next turn.)
// End of the generated card header.
// Phase draft c2dd69afd24f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Haystack
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&phase_out(target()))],
    )
    .card();
