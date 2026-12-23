// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfire Dwarf {R}
//! Creature — Dwarf, 1/1
//!
//! {R}, Sacrifice this creature: It deals 1 damage to each creature without flying.
// End of the generated card header.
// Phase draft 050870a716e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfireDwarf
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
