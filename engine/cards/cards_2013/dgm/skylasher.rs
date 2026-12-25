// Generated from the card store by `just card header`: notes go below the end marker.
//! Skylasher {1}{G}
//! Creature — Insect, 2/2
//!
//! Flash
//! This spell can't be countered.
//! Reach, protection from blue
// End of the generated card header.
// Provisional (unread 520117cc1e9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skylasher
    .keywords(Keywords::FLASH.union(Keywords::REACH))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
    ])
    .card();
