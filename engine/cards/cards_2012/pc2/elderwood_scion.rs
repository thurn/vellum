// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderwood Scion {3}{G}{W}
//! Creature — Elemental, 4/4
//!
//! Trample, lifelink
//! Spells you cast that target this creature cost {2} less to cast.
//! Spells your opponents cast that target this creature cost {2} more to cast.
// End of the generated card header.
// Provisional (unread 241d5baad2d4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderwoodScion
    .keywords(Keywords::LIFELINK.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            targets_this(),
            SpellCost::Less(2),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(2),
        )),
    ])
    .card();
