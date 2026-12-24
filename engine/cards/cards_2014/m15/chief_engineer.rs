// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Engineer {1}{U}
//! Creature — Vedalken Artificer, 1/3
//!
//! Artifact spells you cast have convoke. (Your creatures can help cast those spells. Each creature
//! you tap while casting an artifact spell pays for {1} or one mana of that creature's color.)
// End of the generated card header.
// Provisional (unread 88418e87bf92, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChiefEngineer
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::GrantPayment {
            spells: Filter::Types(Types::ARTIFACT),
            keyword: Keywords::CONVOKE,
        },
        when: When::AsUsual,
    })])
    .card();
