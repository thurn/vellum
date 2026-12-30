// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Velociraptor {2}{R}
//! Creature — Dinosaur, 3/2
//!
//! First strike
//! Dinosaur spells you cast have prowl {2}{R}. (You may cast a spell for its prowl cost if you
//! dealt combat damage to a player this turn with a creature with any of its creature types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

pub static CARD: CardDef = Printed::HuntingVelociraptor
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange::spells_have(
        Players::You,
        Filter::Subtype(Subtype::Dinosaur),
        CostKeyword::Prowl,
        mana("{2}{R}"),
    ))])
    .card();
