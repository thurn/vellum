// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray Fillet, Wave Warrior {2}{U}
//! Legendary Creature — Fish Mutant, 0/2
//!
//! Flying
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Whenever a creature you control with a counter on it deals combat damage to a player, draw a
//! card.
// End of the generated card header.
// Provisional (unread b6e3b125dc14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::RayFilletWaveWarrior
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::evolve(),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
