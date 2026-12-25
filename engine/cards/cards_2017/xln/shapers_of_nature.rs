// Generated from the card store by `just card header`: notes go below the end marker.
//! Shapers of Nature {1}{G}{U}
//! Creature — Merfolk Shaman, 3/3
//!
//! {3}{G}: Put a +1/+1 counter on target creature.
//! {2}{U}, Remove a +1/+1 counter from a creature you control: Draw a card.
// End of the generated card header.
// Provisional (unread bfc727a78b99, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShapersOfNature
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}")))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
