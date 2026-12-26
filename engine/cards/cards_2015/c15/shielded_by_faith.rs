// Generated from the card store by `just card header`: notes go below the end marker.
//! Shielded by Faith {1}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has indestructible.
//! Whenever a creature enters, you may attach this Aura to that creature.
// End of the generated card header.
// Provisional (unread 9de2629975c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldedByFaith
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &attach(this(), that_card()))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
