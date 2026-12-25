// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of New Prahv {W}{W}{U}{U}
//! Creature — Sphinx, 4/3
//!
//! Flying, vigilance
//! Spells your opponents cast that target this creature cost {2} more to cast.
// End of the generated card header.
// Provisional (unread d90127a554e5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfNewPrahv
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachOpponent,
        targets_this(),
        SpellCost::More(2),
    ))])
    .card();
