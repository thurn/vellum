// Generated from the card store by `just card header`: notes go below the end marker.
//! Wren's Run Vanquisher {1}{G}
//! Creature — Elf Warrior, 3/3
//!
//! As an additional cost to cast this spell, reveal an Elf card from your hand or pay {3}.
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrensRunVanquisher
    .keywords(Keywords::DEATHTOUCH)
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Elf))),
        Cost::mana(ManaCost::generic(3)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
