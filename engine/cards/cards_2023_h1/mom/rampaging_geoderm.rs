// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Geoderm {2}{R}{G}
//! Creature — Dinosaur Beast, 3/3
//!
//! Trample, haste
//! Whenever you attack, target attacking creature gets +1/+1 until end of turn. If it's attacking a
//! battle, put a +1/+1 counter on it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingGeoderm
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Attacking,
        ])))
        .effect(&if_else(
            Condition::AttackingBattle(target()),
            &add_counters(target(), CounterKind::PlusOne, 1),
            &modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GEODERM: &str = Card::RampagingGeoderm;
    const SIEGE: &str = Card::InvasionOfZendikar;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Rampaging Geoderm puts a counter on a creature attacking a battle")
            .interaction(&[SIEGE])
            .battlefield(P0, &[GEODERM, SIEGE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GEODERM),
                ME.chooses(DecisionKind::AttackTarget, SIEGE),
                Resolve,
                ME.counters(GEODERM, CounterKind::PlusOne, 1),
                ME.pt(GEODERM, 4, 4),
            ]),
        Scenario::new("Rampaging Geoderm gives +1/+1 to a creature attacking a player")
            .interaction(&[SIEGE])
            .battlefield(P0, &[GEODERM, SIEGE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GEODERM),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                Resolve,
                ME.counters(GEODERM, CounterKind::PlusOne, 0),
                ME.pt(GEODERM, 4, 4),
            ]),
    ];
}
