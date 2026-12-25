// Generated from the card store by `just card header`: notes go below the end marker.
//! Entish Restoration {2}{G}
//! Instant
//!
//! Sacrifice a land. Search your library for up to two basic land cards, put them onto the
//! battlefield tapped, then shuffle. If you control a creature with power 4 or greater, instead
//! search your library for up to three basic land cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

const fn search(count: u8) -> Effect {
    Effect::Search {
        player: Players::You,
        filter: BASIC_LAND,
        count: Amount::Fixed(count),
        found: Found::OntoBattlefieldTapped,
    }
}

pub static CARD: CardDef = Printed::EntishRestoration
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
        if_else(
            exists(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(4),
            ]))),
            &search(3),
            &search(2),
        ),
    ]))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
