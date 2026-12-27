// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaleidostone {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {5}, {T}, Sacrifice this artifact: Add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kaleidostone
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana_of(
            Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
