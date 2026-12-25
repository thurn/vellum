// Generated from the card store by `just card header`: notes go below the end marker.
//! Scouting Hawk {2}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! Keen Sight — When this creature enters, if an opponent controls more lands than you, search your
//! library for a basic Plains card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 669bd6ffc2f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScoutingHawk
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ),
            Comparison::MoreThan,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Keen Sight")])
    .card();
