// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconnaissance Mission {2}{U}{U}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a player, you may draw a card.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 180979af6932, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ReconnaissanceMission
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(you(), &draw(you(), 1))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
