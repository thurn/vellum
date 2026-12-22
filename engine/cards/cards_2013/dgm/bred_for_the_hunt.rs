// Generated from the card store by `just card header`: notes go below the end marker.
//! Bred for the Hunt {1}{G}{U}
//! Enchantment
//!
//! Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, you
//! may draw a card.
// End of the generated card header.
// Phase draft 739aae0e8884: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BredForTheHunt
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
