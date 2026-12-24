// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Riddles {U}{B}
//! Artifact — Equipment
//!
//! Equipped creature has fear. (It can't be blocked except by artifact creatures and/or black
//! creatures.)
//! Whenever equipped creature deals combat damage to a player, you may draw a card.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 191c0d971f7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MaskOfRiddles
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(you(), &draw(you(), 1))),
        Ability::equip(mana("{2}")),
    ])
    .card();
