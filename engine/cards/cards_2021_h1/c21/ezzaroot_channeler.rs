// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezzaroot Channeler {5}{G}
//! Creature — Treefolk Druid, 4/6
//!
//! Reach
//! Creature spells you cast cost {X} less to cast, where X is the amount of life you gained this
//! turn.
//! {T}: You gain 2 life.
// End of the generated card header.
// Provisional (unread 25d985e856a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzzarootChanneler
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::LessBy(&Amount::Tally(
                Players::You,
                Tally::LifeGained,
                Span::ThisTurn,
            )),
        ))
        .where_x(),
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 2)),
    ])
    .card();
