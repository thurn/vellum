// Generated from the card store by `just card header`: notes go below the end marker.
//! Far Wanderings {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield tapped, then
//! shuffle.
//! Threshold — If there are seven or more cards in your graveyard, instead search your library for
//! up to three basic land cards, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::FarWanderings
    .abilities(&[Ability::spell().effect(&if_else(
        THRESHOLD,
        &Effect::Search {
            player: Players::You,
            filter: BASIC_LAND,
            count: Amount::Fixed(3),
            found: Found::OntoBattlefieldTapped,
        },
        &search(you(), BASIC_LAND, Found::OntoBattlefieldTapped),
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .card();
