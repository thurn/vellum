// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of the Woods {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature blocks or becomes blocked, it gets +0/+3 until end of turn and you
//! gain 1 life.
// End of the generated card header.
// Provisional (unread e34667a05672, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfTheWoods
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BlocksOrBecomesBlocked { by: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            modify(
                Objects::AttachedTo,
                &[Modification::ModifyPt(0, 3)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
