// Generated from the card store by `just card header`: notes go below the end marker.
//! Dockside Extortionist {1}{R}
//! Creature — Goblin Pirate, 1/2
//!
//! When this creature enters, create X Treasure tokens, where X is the number of artifacts and
//! enchantments your opponents control. (Treasure tokens are artifacts with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DocksideExtortionist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Count(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            Arrival::NONE,
        ))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
