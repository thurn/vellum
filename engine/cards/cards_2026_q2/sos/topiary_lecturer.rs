// Generated from the card store by `just card header`: notes go below the end marker.
//! Topiary Lecturer {2}{G}
//! Creature — Elf Druid, 1/2
//!
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! {T}: Add an amount of {G} equal to this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TopiaryLecturer
    .abilities(&[
        Ability::increment(),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Power(Objects::This),
            )],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOPIARY: &str = "Topiary Lecturer";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Topiary Lecturer's mana counts its +1/+1 counters")
                .permanents(
                    P0,
                    &[Permanent::new(TOPIARY).counters(CounterKind::PlusOne, 2)],
                )
                .hand(P0, &["Centaur Courser"])
                .interaction(&["Centaur Courser"])
                .actions(&[
                    ME.casts("Centaur Courser"),
                    Resolve,
                    ME.controls("Centaur Courser", 1),
                    ME.tapped(TOPIARY, 1),
                ]),
        ];
}
