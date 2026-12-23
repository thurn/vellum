// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Servant {2}
//! Artifact Creature — Construct, 1/3
//!
//! At the beginning of your end step, untap target artifact.
// End of the generated card header.
// Phase draft fda8c703487d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltaicServant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
