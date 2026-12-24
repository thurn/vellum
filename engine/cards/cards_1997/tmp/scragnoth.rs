// Generated from the card store by `just card header`: notes go below the end marker.
//! Scragnoth {4}{G}
//! Creature — Beast, 3/4
//!
//! This spell can't be countered.
//! Protection from blue
// End of the generated card header.
// Provisional (unread 2b2c5ee8e1f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scragnoth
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
