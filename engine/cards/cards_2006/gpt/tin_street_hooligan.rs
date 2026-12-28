// Generated from the card store by `just card header`: notes go below the end marker.
//! Tin Street Hooligan {1}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! When this creature enters, if {G} was spent to cast it, destroy target artifact.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinStreetHooligan
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
