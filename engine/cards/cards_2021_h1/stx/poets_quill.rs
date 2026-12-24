// Generated from the card store by `just card header`: notes go below the end marker.
//! Poet's Quill {1}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
//! Equipped creature gets +1/+1 and has lifelink.
//! Equip {1}{B}
// End of the generated card header.
// Provisional (unread c452896c4a22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoetsQuill
    .abilities(&[
        when_enters(&learn()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
        Ability::equip(mana("{1}{B}")),
    ])
    .card();
