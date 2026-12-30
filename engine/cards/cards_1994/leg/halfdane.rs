// Generated from the card store by `just card header`: notes go below the end marker.
//! Halfdane {1}{W}{U}{B}
//! Legendary Creature — Shapeshifter, 3/3
//!
//! At the beginning of your upkeep, Halfdane's base power and toughness become equal to the power
//! and toughness of target creature other than Halfdane until the end of your next upkeep.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Halfdane
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Other]),
            ))
            .effect(&modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::Power(target()),
                    &Amount::Toughness(target()),
                )],
                Duration::UntilEndOfYourNextUpkeep,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
