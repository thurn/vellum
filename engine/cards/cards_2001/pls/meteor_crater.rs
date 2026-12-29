// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Crater
//! Land
//!
//! {T}: Choose a color of a permanent you control. Add one mana of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ACTIVATE: Effect = Effect::Choice(ChoiceEffect::ChoosePermanentColorForMana(Players::You));

pub static CARD: CardDef = Printed::MeteorCrater
    .abilities(&[Ability::mana_effect(
        Cost::TAP,
        ManaSet::any_color(1),
        &ACTIVATE,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
