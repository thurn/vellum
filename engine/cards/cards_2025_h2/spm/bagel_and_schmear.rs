// Generated from the card store by `just card header`: notes go below the end marker.
//! Bagel and Schmear {1}
//! Artifact — Food
//!
//! Share — {W}, {T}, Sacrifice this artifact: Put a +1/+1 counter on up to one target creature.
//! Draw a card. Activate only as a sorcery.
//! Nosh — {2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BagelAndSchmear
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature().optional())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Share"), FlavorWord::new(1, "Nosh")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
