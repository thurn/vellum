// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbleweed {10}{G}
//! Creature — Plant Elemental, 8/8
//!
//! This spell costs {1} less to cast for each land card in your graveyard.
//! Reach, vigilance, trample
//! When this creature enters, other creatures you control get +3/+3 and gain trample until end of
//! turn.
// End of the generated card header.
// Provisional (unread 7a58f7717be1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rumbleweed
    .keywords(
        Keywords::REACH
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            ))),
        ))
        .on_the_stack(),
        when_enters(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
