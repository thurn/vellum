// Generated from the card store by `just card header`: notes go below the end marker.
//! Manticore Eternal {3}{R}{R}
//! Creature — Zombie Manticore, 5/4
//!
//! Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread d12d1061e2b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManticoreEternal
    .abilities(&[
        Ability::afflict(3),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
