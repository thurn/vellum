// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Charmseeker {6}{U}{B}
//! Creature — Vampire Wizard, 3/4
//!
//! Assist (Another player can pay up to {6} of this spell's cost.)
//! Flying
//! When this creature enters, return target instant, sorcery, or creature card from a graveyard to
//! its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireCharmseeker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
