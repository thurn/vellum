// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Bite {1}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature you don't
//! control. Each opponent gets a poison counter.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousBite
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ),
            add_player_counters(each_opponent(), CounterKind::Poison, 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
