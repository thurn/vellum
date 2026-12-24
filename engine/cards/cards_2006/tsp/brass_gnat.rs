// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass Gnat {1}
//! Artifact Creature — Insect, 1/1
//!
//! Flying
//! This creature doesn't untap during your untap step.
//! At the beginning of your upkeep, you may pay {1}. If you do, untap this creature.
// End of the generated card header.
// Provisional (unread 8d4569fdd8bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrassGnat
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &Effect::Untap(this())),
        ])),
    ])
    .card();
