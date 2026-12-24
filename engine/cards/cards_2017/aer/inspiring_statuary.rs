// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Statuary {3}
//! Artifact
//!
//! Nonartifact spells you cast have improvise. (Your artifacts can help cast those spells. Each
//! artifact you tap after you're done activating mana abilities pays for {1}.)
// End of the generated card header.
// Provisional (unread 90a1c77e29a8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringStatuary
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::GrantPayment {
            spells: Filter::Not(&Filter::Types(Types::ARTIFACT)),
            keyword: Keywords::IMPROVISE,
        },
        when: When::AsUsual,
    })])
    .card();
