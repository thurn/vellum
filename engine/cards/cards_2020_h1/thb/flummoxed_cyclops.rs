// Generated from the card store by `just card header`: notes go below the end marker.
//! Flummoxed Cyclops {3}{R}
//! Creature — Cyclops, 4/4
//!
//! Reach
//! Whenever two or more creatures your opponents control attack, this creature can't block this
//! combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlummoxedCyclops
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::EachOpponent,
        creature(),
        Declared::at_least(2),
    ))
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        },
        Duration::EndOfCombat,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CYCLOPS: &str = Card::FlummoxedCyclops;
    const DEFENDS: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CYCLOPS, Prop::GreenCreature])
        .battlefield(P1, &[Prop::Flier, Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        // Only the other creature is asked whether it blocks.
        DEFENDS
            .titled("Two attackers keep Flummoxed Cyclops from blocking either of them")
            .actions(&[
                THEM.attacks_with(Prop::Flier),
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                THEM.passes(),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(17),
                ME.controls(CYCLOPS, 1),
                THEM.controls(Prop::Flier, 1),
            ]),
        DEFENDS
            .titled("Flummoxed Cyclops blocks a flier that attacks alone")
            .actions(&[
                THEM.attacks_with(Prop::Flier),
                THEM.done_attacking(),
                ME.chooses(DecisionKind::Blocker, CYCLOPS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
