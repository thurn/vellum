// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnifying Glass {3}
//! Artifact
//!
//! {T}: Add {C}.
//! {4}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::MagnifyingGlass
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
