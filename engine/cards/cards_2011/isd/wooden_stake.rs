// Generated from the card store by `just card header`: notes go below the end marker.
//! Wooden Stake {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Whenever equipped creature blocks or becomes blocked by a Vampire, destroy that creature. It
//! can't be regenerated.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 37aaa7844f69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodenStake
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BlocksOrBecomesBlocked {
                        by: Some(&const { Filter::Subtype(Subtype::Vampire) }),
                    },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&destroy_without_regeneration(that_card())),
        Ability::equip(mana("{1}")),
    ])
    .card();
