// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Fiend {4}{R}{R}
//! Creature — Elemental, 7/7
//!
//! Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread facff941a65e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicFiend
    .abilities(&[
        Ability::echo(mana("{4}{R}{R}")),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
