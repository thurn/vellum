// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Key {1}
//! Artifact — Equipment
//!
//! Equipped creature has skulk. (It can't be blocked by creatures with greater power.)
//! Whenever equipped creature deals combat damage to a player, you may draw a card. If you do,
//! discard a card.
//! Equip {2}
// End of the generated card header.
// Phase draft 58c608cf5cf9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SkeletonKey
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SKULK)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
