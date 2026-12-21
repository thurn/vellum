// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Laboratory {2}{U}
//! Enchantment
//!
//! Each player can't cast more than one spell each turn.
// End of the generated card header.
// Phase draft 18db116b6dc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneLaboratory
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::SpellCap {
            spells: Filter::Any,
            limit: 1,
        },
        when: When::Never,
    })])
    .card();
