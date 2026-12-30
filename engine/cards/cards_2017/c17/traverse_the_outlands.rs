// Generated from the card store by `just card header`: notes go below the end marker.
//! Traverse the Outlands {4}{G}
//! Sorcery
//!
//! Search your library for up to X basic land cards, where X is the greatest power among creatures
//! you control. Put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraverseTheOutlands
    .abilities(&[Ability::spell().where_x().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Greatest(
            Stat::Power,
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ),
        found: Found::OntoBattlefieldTapped,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
