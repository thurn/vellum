// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding Agony {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature is dealt damage, this Aura deals that much damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (unread b4176fa1b51f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BindingAgony
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(controller_of(that_card())),
            amount: Amount::Carried,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();
