// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Necropolis
//! Land — Cave
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {4}{B}, {T}, Sacrifice this land: Discover 4. Activate only as a sorcery. (Exile cards from the
//! top of your library until you exile a nonland card with mana value 4 or less. Cast it without
//! paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::HiddenNecropolis
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{4}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&DISCOVER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
