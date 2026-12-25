// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Warhound {1}{W}
//! Creature — Dog, 3/1
//!
//! Vigilance
//! When this creature enters, if an opponent controls more lands than you, search your library for
//! a basic Plains card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread b28d8880066f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalWarhound
    .keywords(Keywords::VIGILANCE)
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
    .card();
