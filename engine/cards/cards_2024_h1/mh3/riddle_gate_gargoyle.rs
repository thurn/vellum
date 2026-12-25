// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddle Gate Gargoyle {W}{U}
//! Artifact Creature — Gargoyle, 2/2
//!
//! Flying
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Whenever you attack, you may pay {E}{E}. When you do, target creature you control gains lifelink
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiddleGateGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
