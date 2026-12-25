// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendent Envoy {1}{W}
//! Enchantment Creature — Griffin, 1/2
//!
//! Flying
//! Aura spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 23659bfa00c6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranscendentEnvoy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Aura),
        SpellCost::Less(1),
    ))])
    .card();
