// Generated from the card store by `just card header`: notes go below the end marker.
//! Prized Unicorn {3}{G}
//! Creature — Unicorn, 2/2
//!
//! All creatures able to block this creature do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrizedUnicorn
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBlock(Objects::This),
        when: When::AsUsual,
    })])
    .card();
