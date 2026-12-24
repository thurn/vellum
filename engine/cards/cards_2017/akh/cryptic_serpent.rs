// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Serpent {5}{U}{U}
//! Creature — Serpent, 6/5
//!
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
// End of the generated card header.
// Provisional (unread b785a8584ff8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticSerpent
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ))),
    ))
    .on_the_stack()])
    .card();
