// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Erebos {3}{B}
//! Enchantment Creature — Zombie, 2/2
//!
//! Constellation — Whenever this creature or another enchantment you control enters, exile target
//! player's graveyard.
// End of the generated card header.
// Phase draft da9a7d30ad7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AgentOfErebos
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&exile(graveyard_of(&target_player())))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
