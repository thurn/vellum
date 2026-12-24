// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammerhead, Maggia Boss {1}{B}
//! Legendary Creature — Human Rogue Villain, 2/1
//!
//! Sacrifice another creature or artifact: Put a +1/+1 counter on Hammerhead.
// End of the generated card header.
// Provisional (unread 27c18e04ea5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerheadMaggiaBoss
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]),
        )]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
