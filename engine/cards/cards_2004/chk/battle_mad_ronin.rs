// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle-Mad Ronin {1}{R}
//! Creature — Human Samurai, 1/1
//!
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread ef0359f08093, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleMadRonin
    .abilities(&[
        Ability::bushido(2),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
