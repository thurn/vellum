// Generated from the card store by `just card header`: notes go below the end marker.
//! Tireless Provisioner {2}{G}
//! Creature — Elf Scout, 3/2
//!
//! Landfall — Whenever a land you control enters, create a Food token or a Treasure token. (Food is
//! an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life." Treasure is an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, TREASURE};
use vellum_card::{Subject, TriggerEvent};

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::LAND), yours()])),
);

pub static CARD: CardDef = Printed::TirelessProvisioner
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .effect(&Effect::Choice(ChoiceEffect::CreateOneOf {
            tokens: &[&FOOD, &TREASURE],
        }))])
    .card()
    .creating(&[&FOOD, &TREASURE]);
