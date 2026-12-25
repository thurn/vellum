// Generated from the card store by `just card header`: notes go below the end marker.
//! Lead Pipe {B}
//! Artifact — Clue Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature dies, each opponent loses 1 life.
//! {2}, Sacrifice this Equipment: Draw a card.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 8ca0e2c73dcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadPipe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&lose_life(each_opponent(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::equip(mana("{2}")),
    ])
    .card();
