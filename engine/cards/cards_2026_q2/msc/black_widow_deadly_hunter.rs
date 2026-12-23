// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Widow, Deadly Hunter {2}{B}
//! Legendary Creature — Human Assassin Hero, 3/3
//!
//! Deathtouch
//! Whenever a creature you control with deathtouch deals combat damage to a player, you draw a card
//! and lose 1 life.
// End of the generated card header.
// Phase draft d2c01dd0409e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BlackWidowDeadlyHunter
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::DEATHTOUCH),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .card();
