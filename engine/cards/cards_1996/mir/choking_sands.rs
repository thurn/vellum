// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Sands {1}{B}{B}
//! Sorcery
//!
//! Destroy target non-Swamp land. If that land was nonbasic, Choking Sands deals 2 damage to the
//! land's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChokingSands
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Subtype(Subtype::Swamp)),
            ]),
        ))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ),
            &sequence(&[
                destroy(target()),
                deal_damage_to(controller_of(target()), 2),
            ]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Land)),
        (2, Reference::The(ReferenceNoun::Land)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
