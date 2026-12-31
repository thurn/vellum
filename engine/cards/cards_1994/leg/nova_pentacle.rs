// Generated from the card store by `just card header`: notes go below the end marker.
//! Nova Pentacle {4}
//! Artifact
//!
//! {3}, {T}: The next time a source of your choice would deal damage to you this turn, that damage
//! is dealt to target creature of an opponent's choice instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::OpponentsChoice;

const OPPONENTS_CHOICE: TargetSpec = TargetSpec {
    chosen_by_opponent: Some(OpponentsChoice::Any),
    ..TargetSpec::creature()
};

pub static CARD: CardDef = Printed::NovaPentacle
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&OPPONENTS_CHOICE)
            .effect(&redirect_next_event_from_chosen_source(
                Recipients::Permanents(target()),
            ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
