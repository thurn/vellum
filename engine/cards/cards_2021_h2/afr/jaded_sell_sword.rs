// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaded Sell-Sword {3}{R}
//! Creature — Dragon Warrior, 4/3
//!
//! When this creature enters, if mana from a Treasure was spent to cast it, it gains first strike
//! and haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadedSellSword
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::This,
                from: Subtype::Treasure,
            }),
            Comparison::MoreThan,
            Amount::Fixed(0),
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
