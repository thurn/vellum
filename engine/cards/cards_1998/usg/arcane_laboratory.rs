// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Laboratory {2}{U}
//! Enchantment
//!
//! Each player can't cast more than one spell each turn.
// End of the generated card header.
// Provisional (unread 18db116b6dc7, rulings, ui): `just set debt` says what is left to settle.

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
