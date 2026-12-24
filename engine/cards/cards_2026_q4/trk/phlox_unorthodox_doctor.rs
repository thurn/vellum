// Generated from the card store by `just card header`: notes go below the end marker.
//! Phlox, Unorthodox Doctor {2}{G}{W}
//! Legendary Creature — Denobulan Doctor, 3/4
//!
//! Trample
//! Whenever a creature you control with a counter on it deals combat damage to a player, draw a
//! card.
// End of the generated card header.
// Provisional (unread 9e939844ecf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::PhloxUnorthodoxDoctor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_any_counter(),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&draw(you(), 1))])
    .card();
