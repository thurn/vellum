// Generated from the card store by `just card header`: notes go below the end marker.
//! Haruspex {3}{G}
//! Creature — Tyranid, 2/2
//!
//! Rapacious Hunger — Whenever another creature dies, put a +1/+1 counter on this creature.
//! Devouring Monster — {T}, Remove X +1/+1 counters from this creature: Add X mana of any one
//! color.
// End of the generated card header.
// Provisional (unread 2c5239e81732, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Haruspex
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove_x(CounterKind::PlusOne)]),
            &[Term::counted_of_one_color(Amount::X)],
        ),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Rapacious Hunger"),
        FlavorWord::new(1, "Devouring Monster"),
    ])
    .card();
