// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Scuttler {2}{U}
//! Artifact Creature — Crab, 1/3
//!
//! This creature can't be blocked.
//! When this creature enters, tap target creature an opponent controls and put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread ec656961eb3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GildedScuttler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
