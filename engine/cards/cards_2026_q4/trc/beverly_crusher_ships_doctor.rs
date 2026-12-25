// Generated from the card store by `just card header`: notes go below the end marker.
//! Beverly Crusher, Ship's Doctor {2}{W}
//! Legendary Creature — Human Doctor, 2/2
//!
//! Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on each of up to
//! three target creatures.
// End of the generated card header.
// Provisional (unread c00bfe162b1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeverlyCrusherShipsDoctor
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .card();
