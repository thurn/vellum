// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Progenitus {3}{G}
//! Creature — Elf Druid, 1/3
//!
//! Whenever a player taps a Mountain, Forest, or Plains for mana, that player adds one mana of any
//! type that land produced.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfProgenitus
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Mountain),
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Plains),
        ])),
        Added::TypeProduced,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
