// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Avenger {7}
//! Artifact Creature — Golem, 2/2
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! Remove a +1/+1 counter from this creature: This creature gains your choice of flying, first
//! strike, or haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunarAvenger
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)])).effect(
            &modify_by_choice(
                this(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
