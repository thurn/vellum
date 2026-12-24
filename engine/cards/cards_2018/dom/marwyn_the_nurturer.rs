// Generated from the card store by `just card header`: notes go below the end marker.
//! Marwyn, the Nurturer {2}{G}
//! Legendary Creature — Elf Druid, 1/1
//!
//! Whenever another Elf you control enters, put a +1/+1 counter on Marwyn.
//! {T}: Add an amount of {G} equal to Marwyn's power.
// End of the generated card header.
// Provisional (unread 42b1ed36b3d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MarwynTheNurturer
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Power(Objects::This),
            )],
        ),
    ])
    .card();
