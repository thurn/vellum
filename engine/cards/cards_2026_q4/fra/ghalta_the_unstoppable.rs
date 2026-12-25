// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghalta the Unstoppable {8}{G}
//! Legendary Creature — Elder Dinosaur, 8/8
//!
//! This spell costs {X} less to cast, where X is the greatest power among creatures you control.
//! Trample
//! Other creatures you control have trample.
// End of the generated card header.
// Provisional (unread 9e9e92f9c6c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhaltaTheUnstoppable
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
