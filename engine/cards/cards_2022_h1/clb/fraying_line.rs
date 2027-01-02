// Generated from the card store by `just card header`: notes go below the end marker.
//! Fraying Line {4}
//! Artifact
//!
//! When this artifact enters, put a rope counter on target creature you control.
//! At the beginning of each player's upkeep, that player may pay {2}. If they do, they put a rope
//! counter on a creature they control. Otherwise, exile this artifact and each creature without a
//! rope counter on it, then remove all rope counters from all creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This artifact and each creature without a rope counter on it".
const FRAYED: Objects = Objects::And(
    &this(),
    &permanents(Filter::All(&[
        creature(),
        Filter::Not(&with_counter(CounterKind::Rope)),
    ])),
);

pub static CARD: CardDef = Printed::FrayingLine
    .abilities(&[
        when_enters(&add_counters(target(), CounterKind::Rope, 1)).target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may_pay(that_player(), mana("{2}")),
                if_else(
                    Condition::Did,
                    &sequence(&[
                        choose(
                            that_player(),
                            permanents_controlled_by(&Players::ThatPlayer, creature()),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        player_adds_counters(that_player(), those(), CounterKind::Rope, 1),
                    ]),
                    &sequence(&[
                        exile(FRAYED),
                        remove_all_counters_of_kind(&permanents(creature()), CounterKind::Rope),
                    ]),
                ),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).says_each().joined(&[Join::Stop, Join::Then])])
    .card();
