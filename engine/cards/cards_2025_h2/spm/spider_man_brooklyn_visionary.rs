// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, Brooklyn Visionary {4}{G}
//! Legendary Creature — Spider Human Hero, 4/3
//!
//! Web-slinging {2}{G} (You may cast this spell for {2}{G} if you also return a tapped creature you
//! control to its owner's hand.)
//! When Spider-Man enters, search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManBrooklynVisionary
    .abilities(&[when_enters(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{2}{G}"),
    )])
    .card();
