// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the White Orchid {W}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike
//! When this creature enters, if an opponent controls more lands than you, you may search your
//! library for a Plains card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread f7e75a625364, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheWhiteOrchid
    .keywords(Keywords::FIRST_STRIKE)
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
                Found::OntoBattlefield,
            ),
        ))])
    .card();
