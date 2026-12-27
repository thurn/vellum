// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmeadow Stalwart {W}
//! Creature — Kithkin Soldier, 2/2
//!
//! As an additional cost to cast this spell, reveal a Kithkin card from your hand or pay {3}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldmeadowStalwart
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Kithkin))),
        Cost::mana(ManaCost::generic(3)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
