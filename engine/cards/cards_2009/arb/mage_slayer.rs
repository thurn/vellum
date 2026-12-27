// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Slayer {1}{R}{G}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, it deals damage equal to its power to the player or
//! planeswalker it's attacking.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EQUIPPED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::MageSlayer
    .abilities(&[
        Ability::triggered(&EQUIPPED_ATTACKS).effect(&damage_from(
            Objects::TriggeredOn,
            &Recipients::AttackedBy(Objects::TriggeredOn),
            Amount::Power(Objects::TriggeredOn),
        )),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
