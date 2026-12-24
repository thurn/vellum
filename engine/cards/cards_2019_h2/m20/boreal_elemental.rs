// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Elemental {4}{U}
//! Creature — Elemental, 3/4
//!
//! Flying
//! Spells your opponents cast that target this creature cost {2} more to cast.
// End of the generated card header.
// Provisional (unread b41e79db7ec8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachOpponent,
        targets_this(),
        SpellCost::More(2),
    ))])
    .card();
