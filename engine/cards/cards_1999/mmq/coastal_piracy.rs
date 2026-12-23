// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Piracy {2}{U}{U}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to an opponent, you may draw a card.
// End of the generated card header.
// Phase draft 5f89938e42cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CoastalPiracy
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
