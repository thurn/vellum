// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullport Merchant {2}{B}
//! Creature — Dwarf Citizen, 1/4
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! {1}{B}, Sacrifice another creature or a Treasure: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SkullportMerchant
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::ANOTHER]),
                Filter::Subtype(Subtype::Treasure),
            ]))],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
