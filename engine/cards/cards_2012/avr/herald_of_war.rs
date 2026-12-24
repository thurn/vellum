// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of War {3}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Whenever this creature attacks, put a +1/+1 counter on it.
//! Angel spells and Human spells you cast cost {1} less to cast for each +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread f64b2750f1e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfWar
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Angel),
                Filter::Subtype(Subtype::Human),
            ]),
            SpellCost::LessBy(&Amount::Counters(Objects::This, CounterKind::PlusOne)),
        )),
    ])
    .card();
