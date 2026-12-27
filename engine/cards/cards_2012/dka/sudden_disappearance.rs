// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Disappearance {5}{W}
//! Sorcery
//!
//! Exile all nonland permanents target player controls. Return the exiled cards to the battlefield
//! under their owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenDisappearance
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(permanents_controlled_by(
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                )),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
