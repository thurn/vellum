// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Servant {2}
//! Artifact Creature — Construct, 1/3
//!
//! At the beginning of your end step, untap target artifact.
// End of the generated card header.
// Provisional (unread fda8c703487d, rulings, ui): `just set debt` says what is left to settle.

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
