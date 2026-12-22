// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Gorgers {2}{R}{R}
//! Creature — Vampire Berserker, 5/3
//!
//! This creature attacks each combat if able.
//! Madness {3}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 9f81fca62c80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsatiableGorgers
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{R}"))])
    .card();
