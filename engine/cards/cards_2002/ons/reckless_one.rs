// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless One {3}{R}
//! Creature — Goblin Avatar, */*
//!
//! Haste
//! Reckless One's power and toughness are each equal to the number of Goblins on the battlefield.
// End of the generated card header.
// Provisional (unread 04afd73c0cfd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessOne
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
        )],
    })])
    .card();
