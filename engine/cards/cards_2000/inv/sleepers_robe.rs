// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleeper's Robe {U}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black
//! creatures.)
//! Whenever enchanted creature deals combat damage to an opponent, you may draw a card.
// End of the generated card header.
// Phase draft f1422a2c5542: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SleepersRobe
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
        Ability::triggered(
            &Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
