// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Rhetoric {2}{W}
//! Enchantment Creature — Spirit, 1/4
//!
//! Each player can't cast more than one spell each turn.
// End of the generated card header.
// Provisional (unread 0512ff91f35d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfRhetoric
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::SpellCap {
            spells: Filter::Any,
            limit: 1,
        },
        when: When::Never,
    })])
    .card();
