// Generated from the card store by `just card header`: notes go below the end marker.
//! Pensive Professor {1}{U}{U}
//! Creature — Human Wizard, 0/2
//!
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! Whenever one or more +1/+1 counters are put on this creature, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PensiveProfessor
    .abilities(&[
        Ability::increment(),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
