// Generated from the card store by `just card header`: notes go below the end marker.
//! Space Marine Scout {2}{W}
//! Creature — Astartes Scout, 2/1
//!
//! First strike, vigilance
//! Concealed Position — When this creature enters, if an opponent controls more lands than you, you
//! may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread c62f7aad5bbf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpaceMarineScout
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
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
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Plains),
                Found::OntoBattlefieldTapped,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Concealed Position")])
    .card();
