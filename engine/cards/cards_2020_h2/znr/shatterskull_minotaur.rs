// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatterskull Minotaur {4}{R}{R}
//! Creature — Minotaur Warrior, 5/4
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! Haste
// End of the generated card header.
// Provisional (unread 6e5c2adf6103, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatterskullMinotaur
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Party(Players::You)),
    ))
    .on_the_stack()])
    .card();
