// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellish Sideswipe {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Destroy target creature or Vehicle. If the sacrificed permanent was a Vehicle, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellishSideswipe
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Sacrifice),
                    Filter::Subtype(Subtype::Vehicle),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
