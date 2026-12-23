// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen Sense {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Phase draft 0b9013e42dd6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::KeenSense
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::deals_damage(Subject::AttachedTo, Dealing::Any, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
