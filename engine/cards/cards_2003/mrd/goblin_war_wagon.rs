// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Wagon {4}
//! Artifact Creature — Juggernaut, 3/3
//!
//! This creature doesn't untap during your untap step.
//! At the beginning of your upkeep, you may pay {2}. If you do, untap this creature.
// End of the generated card header.
// Provisional (unread 13acc73c79f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWarWagon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &Effect::Untap(this())),
        ])),
    ])
    .card();
