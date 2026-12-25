// Generated from the card store by `just card header`: notes go below the end marker.
//! Fretwork Colony {1}{B}
//! Creature — Insect, 1/1
//!
//! This creature can't block.
//! At the beginning of your upkeep, put a +1/+1 counter on this creature and you lose 1 life.
// End of the generated card header.
// Provisional (unread ab0470c2ea72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FretworkColony
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            lose_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).says_you_at(&[1]).joined(&[Join::And])])
    .card();
