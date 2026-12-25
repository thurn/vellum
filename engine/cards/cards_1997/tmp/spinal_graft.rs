// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Graft {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! When enchanted creature becomes the target of a spell or ability, destroy that creature. It
//! can't be regenerated.
// End of the generated card header.
// Provisional (unread a730faf3fdd6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalGraft
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTarget,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&destroy_without_regeneration(that_card())),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
