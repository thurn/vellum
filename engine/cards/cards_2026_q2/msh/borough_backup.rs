// Generated from the card store by `just card header`: notes go below the end marker.
//! Borough Backup {4}{W}
//! Sorcery
//!
//! Create two 3/2 white Hero creature tokens with vigilance.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft f9ddbc3ebe39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Borough Backup
static HERO: CardDef = Token::HeroToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::BoroughBackup
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &HERO, 2)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card()
    .creating(&[&HERO]);
