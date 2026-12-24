// Generated from the card store by `just card header`: notes go below the end marker.
//! Ophidian Eye {2}{U}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Whenever enchanted creature deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Provisional (unread e9aa49e3c6b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::OphidianEye
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::deals_damage(Subject::AttachedTo, Dealing::Any, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
