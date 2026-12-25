// Generated from the card store by `just card header`: notes go below the end marker.
//! Knife {R}
//! Artifact — Clue Equipment
//!
//! During your turn, equipped creature gets +1/+0 and has first strike.
//! {2}, Sacrifice this Equipment: Draw a card.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 6fb6aaf74327, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Knife
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::equip(mana("{2}")),
    ])
    .card();
