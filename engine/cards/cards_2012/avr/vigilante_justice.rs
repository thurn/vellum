// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigilante Justice {3}{R}
//! Enchantment
//!
//! Whenever a Human you control enters, this enchantment deals 1 damage to any target.
// End of the generated card header.
// Phase draft 67b7c467f300: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VigilanteJustice
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
