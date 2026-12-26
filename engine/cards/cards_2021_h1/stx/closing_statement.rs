// Generated from the card store by `just card header`: notes go below the end marker.
//! Closing Statement {3}{W}{B}
//! Instant
//!
//! This spell costs {2} less to cast during your end step.
//! Destroy target creature or planeswalker you don't control. Put a +1/+1 counter on up to one
//! target creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClosingStatement
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::End),
        }),
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&sequence(&[
                destroy(target()),
                add_counters(nth_target(1), CounterKind::PlusOne, 1),
            ])),
    ])
    .card();
