// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Boots {1}
//! Artifact — Equipment
//!
//! Equipped creature has flying.
//! Whenever equipped creature deals combat damage to a player, draw a card, then discard a card.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 45f195415a4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ZephyrBoots
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::equip(mana("{2}")),
    ])
    .card();
