// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Celebrant {W}{B}
//! Creature — Vampire, 1/2
//!
//! Whenever this creature or another creature or planeswalker you control dies, each opponent loses
//! 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelCelebrant
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::ThisOr(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            yours(),
        ])),
    ))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
