// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Curiosity {2}{U}{U}
//! Enchantment Creature — Cat Glimmer, 4/3
//!
//! Flash
//! Whenever a creature you control deals combat damage to a player, draw a card.
//! When Enduring Curiosity dies, if it was a creature, return it to the battlefield under its
//! owner's control. It's an enchantment. (It's not a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::EnduringCuriosity
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(creature_you_control()),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
        returns_as_an_enchantment(),
    ])
    .card();
