// Generated from the card store by `just card header`: notes go below the end marker.
//! T'Pol, Vulcan Representative {4}{U}
//! Legendary Creature — Vulcan Scientist, 4/3
//!
//! When T'Pol enters, tap target creature an opponent controls and put two stun counters on it. (If
//! a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread b8776a803f96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TpolVulcanRepresentative
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 2),
        ]))])
    .card();
