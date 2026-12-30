// Generated from the card store by `just card header`: notes go below the end marker.
//! Owen Grady, Raptor Trainer {1}{R}{G}
//! Legendary Creature — Human Soldier Scientist, 3/2
//!
//! Partner with Blue, Loyal Raptor
//! {T}: Put your choice of a reach, menace, trample, or haste counter on target Dinosaur. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CounterKind;

pub static CARD: CardDef = Printed::OwenGradyRaptorTrainer
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Blue, Loyal Raptor")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Blue, Loyal Raptor"),
        )),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Dinosaur),
            ))
            .effect(&add_counter_of_choice(
                target(),
                &[
                    CounterKind::Reach,
                    CounterKind::Menace,
                    CounterKind::Trample,
                    CounterKind::Haste,
                ],
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
