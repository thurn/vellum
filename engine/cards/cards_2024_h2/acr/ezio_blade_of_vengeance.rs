// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezio, Blade of Vengeance {3}{U}{B}
//! Legendary Creature — Human Assassin, 5/5
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever an Assassin you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Phase draft 6180110891c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::EzioBladeOfVengeance
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Assassin),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&draw(you(), 1))])
    .card();
