// Generated from the card store by `just card header`: notes go below the end marker.
//! Ore-Scale Guardian {5}{R}{R}
//! Creature — Dragon, 4/4
//!
//! This spell costs {1} less to cast for each land card in your graveyard.
//! Flying, haste
// End of the generated card header.
// Provisional (unread d58e149b86c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OreScaleGuardian
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::LAND),
        ))),
    ))
    .on_the_stack()])
    .card();
