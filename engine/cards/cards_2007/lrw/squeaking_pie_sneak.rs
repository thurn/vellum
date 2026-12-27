// Generated from the card store by `just card header`: notes go below the end marker.
//! Squeaking Pie Sneak {1}{B}
//! Creature — Goblin Rogue, 2/2
//!
//! As an additional cost to cast this spell, reveal a Goblin card from your hand or pay {3}.
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SqueakingPieSneak
    .keywords(Keywords::FEAR)
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Goblin))),
        Cost::mana(ManaCost::generic(3)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
