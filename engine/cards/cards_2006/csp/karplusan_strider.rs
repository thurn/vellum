// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Strider {3}{G}
//! Creature — Yeti, 3/4
//!
//! This creature can't be the target of blue or black spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarplusanStrider
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedBySpells {
            objects: Objects::This,
            spells: Filter::Colors(Colors::BLUE.union(Colors::BLACK)),
        },
        when: When::Never,
    })])
    .card();
