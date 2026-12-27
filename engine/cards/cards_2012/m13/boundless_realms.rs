// Generated from the card store by `just card header`: notes go below the end marker.
//! Boundless Realms {6}{G}
//! Sorcery
//!
//! Search your library for up to X basic land cards, where X is the number of lands you control,
//! put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoundlessRealms
    .abilities(&[Ability::spell().where_x().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        found: Found::OntoBattlefieldTapped,
    })])
    .card();
