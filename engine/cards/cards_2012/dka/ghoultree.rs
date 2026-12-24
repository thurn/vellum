// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoultree {7}{G}
//! Creature — Zombie Treefolk, 10/10
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
// End of the generated card header.
// Provisional (unread 6dab7f4bb944, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ghoultree
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        ))),
    ))
    .on_the_stack()])
    .card();
