// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Fables {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Each other Wizard creature you control enters with an additional +1/+1 counter on it.
//! {2}, Remove a +1/+1 counter from a creature you control: Draw a card.
// End of the generated card header.
// Provisional (unread 394222e11187, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfFables
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
