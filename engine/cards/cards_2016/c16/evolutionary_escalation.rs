// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolutionary Escalation {1}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, put three +1/+1 counters on target creature you control and
//! three +1/+1 counters on target creature an opponent controls.
// End of the generated card header.
// Provisional (unread 8df7135ff688, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolutionaryEscalation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                add_counters(nth_target(1), CounterKind::PlusOne, 3),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
