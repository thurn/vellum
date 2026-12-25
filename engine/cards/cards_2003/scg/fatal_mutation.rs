// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Mutation {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature is turned face up, destroy it. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 678795dddad7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalMutation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::TurnedFaceUp, vellum_card::Subject::AttachedTo) },
        )
        .effect(&destroy_without_regeneration(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
