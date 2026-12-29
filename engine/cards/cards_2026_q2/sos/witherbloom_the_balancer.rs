// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherbloom, the Balancer {6}{B}{G}
//! Legendary Creature — Elder Dragon, 5/5
//!
//! Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
//! Flying, deathtouch
//! Instant and sorcery spells you cast have affinity for creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature you control".
static YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::WitherbloomTheBalancer
    .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&YOUR_CREATURES)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::LessBy(&YOUR_CREATURES),
        )),
    ])
    .card();
