// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconnaissance Mission {2}{U}{U}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a player, you may draw a card.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 180979af6932: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
