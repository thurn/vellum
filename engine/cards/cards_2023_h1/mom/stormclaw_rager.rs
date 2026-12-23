// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormclaw Rager {1}{B}{R}
//! Creature — Ogre Warrior, 2/2
//!
//! {1}, Sacrifice another creature or artifact: Put a +1/+1 counter on this creature and draw a
//! card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft d6c9157d6ab2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormclawRager
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ]))],
    ))
    .as_a_sorcery()
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .card();
