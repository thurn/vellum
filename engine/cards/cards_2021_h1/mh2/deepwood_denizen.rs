// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Denizen {2}{G}
//! Creature — Elf Warrior, 3/2
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! {5}{G}, {T}: Draw a card. This ability costs {1} less to activate for each +1/+1 counter on
//! creatures you control.
// End of the generated card header.
// Provisional (unread 7fc4ac2f19e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodDenizen
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{G}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Counters(
                permanents_controlled_by(&Players::You, Filter::Types(Types::CREATURE)),
                CounterKind::PlusOne,
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
