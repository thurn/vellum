// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Mentor {2}{W}
//! Legendary Enchantment
//!
//! When Way of the Mentor enters, empower Jace 5. (Put five loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Whenever you gain life, put a loyalty counter on each planeswalker you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayOfTheMentor
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(5))),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::Loyalty,
            1,
        )),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
