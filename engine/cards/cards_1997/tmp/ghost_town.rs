// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Town
//! Land
//!
//! {T}: Add {C}.
//! {0}: Return this land to its owner's hand. Activate only if it's not your turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostTown
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(ManaCost::NONE))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::You)))
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
