// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgeborn Oreads {2}{R}{R}
//! Enchantment Creature — Nymph, 4/2
//!
//! Constellation — Whenever this creature or another enchantment you control enters, this creature
//! deals 1 damage to any target.
// End of the generated card header.
// Phase draft 30f2308cf594: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ForgebornOreads
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
