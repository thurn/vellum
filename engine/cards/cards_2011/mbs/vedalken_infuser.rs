// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Infuser {3}{U}
//! Creature — Vedalken Wizard, 1/4
//!
//! At the beginning of your upkeep, you may put a charge counter on target artifact.
// End of the generated card header.
// Provisional (unread d52c6940f8be, rulings, ui): `just set debt` says what is left to settle.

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
