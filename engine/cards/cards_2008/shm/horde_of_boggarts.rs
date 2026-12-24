// Generated from the card store by `just card header`: notes go below the end marker.
//! Horde of Boggarts {3}{R}
//! Creature — Goblin, */*
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Horde of Boggarts's power and toughness are each equal to the number of red permanents you
//! control.
// End of the generated card header.
// Provisional (unread 7cdec2936d61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HordeOfBoggarts
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
        )],
    })])
    .card();
