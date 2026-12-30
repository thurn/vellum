// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishadan Pawnshop {2}
//! Artifact
//!
//! {2}, {T}: Shuffle target nontoken permanent you control into its owner's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishadanPawnshop
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Not(&Filter::Token), Filter::Whose(&Players::You)]),
            ))
            .effect(&shuffle_into(Players::OwnerOf(target()), target()))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
