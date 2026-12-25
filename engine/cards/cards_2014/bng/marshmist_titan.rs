// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshmist Titan {6}{B}
//! Creature — Giant, 4/5
//!
//! This spell costs {X} less to cast, where X is your devotion to black. (Each {B} in the mana
//! costs of permanents you control counts toward your devotion to black.)
// End of the generated card header.
// Provisional (unread b8a287a7b698, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshmistTitan
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Devotion {
            players: Players::You,
            colors: Colors::BLACK,
        }),
    ))
    .on_the_stack()
    .where_x()])
    .card();
