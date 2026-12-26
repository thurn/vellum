// Generated from the card store by `just card header`: notes go below the end marker.
//! Heat of Battle {1}{R}
//! Enchantment
//!
//! Whenever a creature blocks, this enchantment deals 1 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 14f9c89eee17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatOfBattle
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Blocks { what: None },
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&deal_damage_to(
        Players::ControllerOf(Objects::TriggeredOn),
        1,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
