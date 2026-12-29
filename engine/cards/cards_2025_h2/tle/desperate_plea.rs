// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Plea {1}{B}
//! Sorcery — Lesson
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Choose one or both —
//! • Return target creature card from your graveyard to the battlefield if its power is less than
//! or equal to the sacrificed creature's power.
//! • Destroy target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperatePlea
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &if_then(
                    Condition::Compare(
                        Amount::Power(target()),
                        Comparison::AtMost,
                        Amount::Power(Objects::Paid(CostAction::Sacrifice)),
                    ),
                    &return_to_battlefield(target()),
                ),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(&destroy(target()), &[TargetSpec::creature()]),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
