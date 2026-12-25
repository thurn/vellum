// Generated from the card store by `just card header`: notes go below the end marker.
//! Creature Bond {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, this Aura deals damage equal to that creature's toughness to the
//! creature's controller.
// End of the generated card header.
// Provisional (unread c0472f306a4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreatureBond
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Players(controller_of(that_card())),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (2, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();
