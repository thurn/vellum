// Generated from the card store by `just card header`: notes go below the end marker.
//! Utrom Scientists {2}{U}
//! Artifact Creature — Utrom Robot Scientist, 2/2
//!
//! When this creature enters, tap up to one target creature and put a stun counter on it. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread 4a8ac6658c56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtromScientists
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))])
    .card();
