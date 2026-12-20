// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Memory {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, you may draw two cards. If you do,
//! discard a card.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft db37b4e70f24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
