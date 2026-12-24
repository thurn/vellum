// Generated from the card store by `just card header`: notes go below the end marker.
//! Ohran Frostfang {3}{G}{G}
//! Snow Creature — Snake, 2/6
//!
//! Attacking creatures you control have deathtouch.
//! Whenever a creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 4bb987990045, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::OhranFrostfang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
