// Generated from the card store by `just card header`: notes go below the end marker.
//! Curiosity {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Provisional (unread 21a5986188c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Curiosity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::deals_damage(Subject::AttachedTo, Dealing::Any, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
