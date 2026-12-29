// Generated from the card store by `just card header`: notes go below the end marker.
//! Blech, Loafing Pest {1}{B}{G}
//! Legendary Creature — Pest, 3/4
//!
//! Whenever you gain life, put a +1/+1 counter on each Pest, Bat, Insect, Snake, and Spider you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlechLoafingPest
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Pest),
                    Filter::Subtype(Subtype::Bat),
                    Filter::Subtype(Subtype::Insect),
                    Filter::Subtype(Subtype::Snake),
                    Filter::Subtype(Subtype::Spider),
                ]),
                yours(),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
