// Generated from the card store by `just card header`: notes go below the end marker.
//! Bred for the Hunt {1}{G}{U}
//! Enchantment
//!
//! Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, you
//! may draw a card.
// End of the generated card header.
// Provisional (unread 739aae0e8884, rulings, ui): `just set debt` says what is left to settle.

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
