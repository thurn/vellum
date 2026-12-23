// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Fabricator {2}{U}
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! Whenever you draw your second card each turn, create a 1/1 colorless Thopter artifact creature
//! token with flying.
//! Crew 2
// End of the generated card header.
// Phase draft 2de161814bbd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Thopter Fabricator
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::ThopterFabricator
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &THOPTER, 1)),
            Ability::crew(2),
        ])
        .card()
        .creating(&[&THOPTER]);
