// Generated from the card store by `just card header`: notes go below the end marker.
//! Corridor Monitor {1}{U}
//! Artifact Creature — Construct, 1/4
//!
//! When this creature enters, untap target artifact or creature you control.
// End of the generated card header.
// Provisional (unread c15c87f359ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorridorMonitor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
