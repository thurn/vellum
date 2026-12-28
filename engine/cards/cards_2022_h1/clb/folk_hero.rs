// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk Hero {1}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever you cast a spell that shares a creature type with
//! this creature, draw a card. This ability triggers only once each turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkHero
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::SharesCreatureTypeWithThis,
    ))
    .effect(&draw(you(), 1))
    .triggers_once_each_turn()])
    .card();
