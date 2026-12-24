// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Renewal {5}{G}
//! Sorcery
//!
//! Search your library for up to three basic land cards, put them onto the battlefield tapped, then
//! shuffle. You gain 7 life.
// End of the generated card header.
// Provisional (unread 139122da64d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissasRenewal
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(3),
            found: Found::OntoBattlefieldTapped,
        },
        gain_life(you(), 7),
    ]))])
    .card();
