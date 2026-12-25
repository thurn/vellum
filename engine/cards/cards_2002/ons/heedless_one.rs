// Generated from the card store by `just card header`: notes go below the end marker.
//! Heedless One {3}{G}
//! Creature — Elf Avatar, */*
//!
//! Trample
//! Heedless One's power and toughness are each equal to the number of Elves on the battlefield.
// End of the generated card header.
// Provisional (unread 790730f7495c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeedlessOne
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
        )],
    })])
    .card();
