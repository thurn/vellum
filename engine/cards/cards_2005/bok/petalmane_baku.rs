// Generated from the card store by `just card header`: notes go below the end marker.
//! Petalmane Baku {1}{G}
//! Creature — Spirit, 1/2
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! {1}, Remove X ki counters from this creature: Add X mana of any one color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetalmaneBaku
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1))),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::remove_x(CounterKind::Ki)]),
            &[Term::counted_of_one_color(Amount::X)],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
