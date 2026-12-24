// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltstorm Angel {3}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! At the beginning of combat on your turn, you may pay {E}{E}. When you do, choose one —
//! • This creature gains vigilance and lifelink until end of turn.
//! • Other creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltstormAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCounters(CounterKind::Energy, 2)],
                    ),
                ),
                reflexive(Condition::Did, 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    this(),
                    &[Modification::AddKeywords(
                        Keywords::VIGILANCE.union(Keywords::LIFELINK),
                    )],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    Objects::Other(&permanents(creature_you_control())),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ])),
    ])
    .card();
