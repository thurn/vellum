// Generated from the card store by `just card header`: notes go below the end marker.
//! Daybreak Chimera {3}{W}{W}
//! Creature — Chimera, 3/3
//!
//! This spell costs {X} less to cast, where X is your devotion to white. (Each {W} in the mana
//! costs of permanents you control counts toward your devotion to white.)
//! Flying
// End of the generated card header.
// Provisional (unread 4d09db46cf93, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaybreakChimera
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Devotion {
            players: Players::You,
            colors: Colors::WHITE,
        }),
    ))
    .on_the_stack()
    .where_x()])
    .card();
