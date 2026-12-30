// Generated from the card store by `just card header`: notes go below the end marker.
//! Desertion {3}{U}{U}
//! Instant
//!
//! Counter target spell. If an artifact or creature spell is countered this way, put that card onto
//! the battlefield under your control instead of into its owner's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Desertion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::CounterOntoBattlefield(
            target(),
            Types::ARTIFACT.union(Types::CREATURE),
        )))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
