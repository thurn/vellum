// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark's Thumb {2}
//! Legendary Artifact
//!
//! If you would flip a coin, instead flip two coins and ignore one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarksThumb
    .abilities(&[Ability::replacing(&Replacement::flips_two_ignoring_one(
        Players::You,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THUMB: &str = Card::KrarksThumb;
    /// "{T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life."
    const SWINDLER: &str = Card::TavernSwindler;

    /// The first two coins of this game differ.
    const DIFFER: u64 = 0;

    const fn flipping(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[SWINDLER])
            .battlefield(P0, &[THUMB, SWINDLER])
            .seed(DIFFER)
    }

    pub const SCENARIOS: &[Scenario] = &[
        flipping("Krark's Thumb keeps the coin that won the flip").actions(&[
            ME.activates(SWINDLER, 0),
            Resolve,
            ME.yes(),
            ME.life(23),
        ]),
        flipping("Krark's Thumb may ignore the coin that won the flip").actions(&[
            ME.activates(SWINDLER, 0),
            Resolve,
            ME.no(),
            ME.life(17),
        ]),
    ];
}
