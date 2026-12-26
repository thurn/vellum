// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Force {5}{U}{U}{U}
//! Creature — Elemental, 7/7
//!
//! At the beginning of each upkeep, you may tap or untap target permanent.
// End of the generated card header.
// Provisional (unread 932801a40a47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalForce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
    ])
    .card();
