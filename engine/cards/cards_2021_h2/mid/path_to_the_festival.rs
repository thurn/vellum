// Generated from the card store by `just card header`: notes go below the end marker.
//! Path to the Festival {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield tapped, then
//! shuffle. Then if there are three or more basic land types among lands you control, scry 1. (Look
//! at the top card of your library. You may put that card on the bottom.)
//! Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathToTheFestival
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        if_then(
            Condition::Compare(
                Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &scry(you(), 1),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{G}"),
        parts: &[],
    }])
    .card();
