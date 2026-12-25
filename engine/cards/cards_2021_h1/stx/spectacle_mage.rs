// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectacle Mage {1}{U}{R}
//! Creature — Bird Shaman, 2/2
//!
//! Flying
//! Instant and sorcery spells you cast with mana value 5 or greater cost {1} less to cast.
// End of the generated card header.
// Provisional (unread d0fc5a819e06, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectacleMage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::All(&[
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            mana_value_at_least(5),
        ]),
        SpellCost::Less(1),
    ))])
    .card();
