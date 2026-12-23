// Generated from the card store by `just card header`: notes go below the end marker.
//! Migratory Route {3}{W}{U}
//! Sorcery
//!
//! Create four 1/1 white Bird creature tokens with flying.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft b29eb7b1e405: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Migratory Route
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MigratoryRoute
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &BIRD, 4)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card()
    .creating(&[&BIRD]);
