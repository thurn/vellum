// Generated from the card store by `just card header`: notes go below the end marker.
//! Troubling Tribbles {2}{W}
//! Creature — Tribble, 0/1
//!
//! This creature can't block.
//! At the beginning of your upkeep, create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (unread f526fb325b5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TroublingTribbles
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&create_copy(you(), this())),
    ])
    .card();
