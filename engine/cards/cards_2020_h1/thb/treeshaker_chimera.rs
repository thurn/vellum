// Generated from the card store by `just card header`: notes go below the end marker.
//! Treeshaker Chimera {5}{G}{G}
//! Creature — Chimera, 8/5
//!
//! All creatures able to block this creature do so.
//! When this creature dies, draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreeshakerChimera
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 3)),
    ])
    .card();
