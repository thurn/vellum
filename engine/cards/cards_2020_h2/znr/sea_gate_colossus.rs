// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Colossus {7}
//! Artifact Creature — Golem Warrior, 7/5
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread a38ae71b609d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGateColossus
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Party(Players::You)),
    ))
    .on_the_stack()])
    .card();
