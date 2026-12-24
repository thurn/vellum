// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightfield Mustang {3}{W}
//! Creature — Horse Mount, 3/3
//!
//! Whenever this creature attacks while saddled, untap it and put a +1/+1 counter on it.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrightfieldMustang
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&sequence(&[
                Effect::Untap(this()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::saddle(1),
    ])
    .card();
