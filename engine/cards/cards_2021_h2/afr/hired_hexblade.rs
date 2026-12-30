// Generated from the card store by `just card header`: notes go below the end marker.
//! Hired Hexblade {1}{B}
//! Creature — Elf Warlock, 2/2
//!
//! When this creature enters, if mana from a Treasure was spent to cast it, you draw a card and you
//! lose 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiredHexblade
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::This,
                from: Subtype::Treasure,
            }),
            Comparison::MoreThan,
            Amount::Fixed(0),
        ))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0)
        .says_you()
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
