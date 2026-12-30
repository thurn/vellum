// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Growth {4}{G}{G}
//! Creature — Elemental Avatar, 4/4
//!
//! This spell costs {1} less to cast for each opponent you have.
//! Trample
//! When this creature enters, each player searches their library for up to two basic land cards,
//! puts them onto the battlefield, then shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::AvatarOfGrowth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::PlayerCount(Players::EachOpponent)),
        ))
        .on_the_stack(),
        when_enters(&for_each_player(
            each_player(),
            &Effect::Search {
                player: that_player(),
                filter: BASIC_LAND,
                count: Amount::Fixed(2),
                found: Found::OntoBattlefield,
            },
        )),
    ])
    .card();
