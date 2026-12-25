// Generated from the card store by `just card header`: notes go below the end marker.
//! Slimefoot's Survey {4}{G}
//! Sorcery
//!
//! Domain — Search your library for up to two land cards that each have a basic land type, put them
//! onto the battlefield tapped, then shuffle. Look at the top X cards of your library, where X is
//! the number of basic land types among lands you control. Put up to one of them on top of your
//! library and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOMAIN: Amount = Amount::Distinct(
    Quality::BasicLandType,
    &permanents(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::SlimefootsSurvey
    .abilities(&[Ability::spell()
        .where_x()
        .effect(&sequence(&[
            Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    land(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Subtype(Subtype::Island),
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Subtype(Subtype::Forest),
                    ]),
                ]),
                count: Amount::Fixed(2),
                found: Found::OntoBattlefieldTapped,
            },
            dig_up_to_top(
                you(),
                DOMAIN,
                Taken::None,
                1,
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ]))
        .domain()])
    .card();
