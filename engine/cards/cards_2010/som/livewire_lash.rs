// Generated from the card store by `just card header`: notes go below the end marker.
//! Livewire Lash {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has "Whenever this creature becomes the target of a spell, this
//! creature deals 2 damage to any target."
//! Equip {2}
// End of the generated card header.
// Provisional (unread 52f1b59f5f46, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivewireLash
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTargetOfSpell,
                vellum_card::Subject::This,
            )
        },
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
