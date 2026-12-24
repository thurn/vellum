// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Memory {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, you may draw two cards. If you do,
//! discard a card.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread db37b4e70f24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MaskOfMemory
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            may(you(), &draw(you(), 2)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
        Ability::equip(mana("{1}")),
    ])
    .card();
