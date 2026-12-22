// Generated from the card store by `just card header`: notes go below the end marker.
//! Shroofus Sproutsire {2}{G}
//! Legendary Creature — Saproling, 1/1
//!
//! Trample
//! Whenever a Saproling you control deals combat damage to a player, create that many 1/1 green
//! Saproling creature tokens.
// End of the generated card header.
// Phase draft f91dfbfd9bd2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Shroofus Sproutsire
use vellum_card::{Dealing, DealtTo, Subject};
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::ShroofusSproutsire
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Saproling),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&create_tokens_arriving(
        you(),
        &SAPROLING,
        Amount::Carried,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SAPROLING]);
