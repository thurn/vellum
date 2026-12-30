// Generated from the card store by `just card header`: notes go below the end marker.
//! Explore the Underdark {4}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards and/or Gate cards, put them onto the
//! battlefield tapped, then shuffle.
//! You take the initiative.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExploreTheUnderdark
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Gate),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
        take_initiative(you()),
    ]))])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
