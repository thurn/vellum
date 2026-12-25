// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Skirge {B}{B}
//! Creature — Phyrexian Imp, 3/2
//!
//! Flying
//! When you cast a creature spell, sacrifice this creature.
// End of the generated card header.
// Provisional (unread a3301a695580, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitteringSkirge
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sacrifice(this()))])
    .card();
