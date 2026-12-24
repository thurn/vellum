// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Warlord {2}{R}{R}
//! Creature — Human Barbarian, */*
//!
//! Keldon Warlord's power and toughness are each equal to the number of non-Wall creatures you
//! control.
// End of the generated card header.
// Provisional (unread f83b46d24936, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonWarlord
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
