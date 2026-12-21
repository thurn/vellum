// Generated from the card store by `just card header`: notes go below the end marker.
//! Zeriam, Golden Wind {3}{W}
//! Legendary Creature — Griffin, 3/4
//!
//! Flying
//! Whenever a Griffin you control deals combat damage to a player, create a 2/2 white Griffin
//! creature token with flying.
// End of the generated card header.
// Phase draft b07413bf5e4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Zeriam, Golden Wind
use vellum_card::{Dealing, DealtTo, Subject};
static GRIFFIN: CardDef = Token::GriffinToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ZeriamGoldenWind
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Griffin),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&create_tokens(you(), &GRIFFIN, 1))])
    .card()
    .creating(&[&GRIFFIN]);
