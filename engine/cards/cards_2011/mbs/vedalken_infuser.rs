// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Infuser {3}{U}
//! Creature — Vedalken Wizard, 1/4
//!
//! At the beginning of your upkeep, you may put a charge counter on target artifact.
// End of the generated card header.
// Phase draft d52c6940f8be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenInfuser
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&may(you(), &add_counters(target(), CounterKind::Charge, 1))),
    ])
    .card();
