// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Dirigible {6}
//! Artifact Creature — Construct, 4/4
//!
//! Flying
//! This creature doesn't untap during your untap step.
//! At the beginning of your upkeep, you may pay {4}. If you do, untap this creature.
// End of the generated card header.
// Phase draft b8f055fa1b28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinDirigible
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{4}")),
            if_then(if_you_do(), &Effect::Untap(this())),
        ])),
    ])
    .card();
