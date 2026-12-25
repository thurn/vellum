// Generated from the card store by `just card header`: notes go below the end marker.
//! Haughty Djinn {1}{U}{U}
//! Creature — Djinn, */4
//!
//! Flying
//! Haughty Djinn's power is equal to the number of instant and sorcery cards in your graveyard.
//! Instant and sorcery spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread c4c183931115, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaughtyDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )))],
        }),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::Less(1),
        )),
    ])
    .card();
