// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunderflock {7}{U}{U}
//! Creature — Elemental, 5/5
//!
//! This spell costs {X} less to cast, where X is the greatest mana value among Elementals you
//! control.
//! Flying
//! When this creature enters, if you cast it, return all non-Elemental creatures to their owners'
//! hands.
// End of the generated card header.
// Provisional (unread 3088aa907f5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunderflock
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Greatest(
                Stat::ManaValue,
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elemental),
                    Filter::Whose(&Players::You),
                ])),
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .effect(&return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Elemental)),
            ])))),
    ])
    .card();
