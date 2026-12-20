// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Altisaur {3}{G}
//! Creature — Dinosaur, 2/5
//!
//! Reach, vigilance
//! Whenever a Dinosaur you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Phase draft 550c57bbd6c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CuriousAltisaur
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Dinosaur),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&draw(you(), 1))])
    .card();
