// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Kavu {2}{R}{G}
//! Creature — Kavu, */*
//!
//! Yavimaya Kavu's power is equal to the number of red creatures on the battlefield.
//! Yavimaya Kavu's toughness is equal to the number of green creatures on the battlefield.
// End of the generated card header.
// Provisional (unread 43303a41a772, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaKavu
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
                Filter::Colors(Colors::RED),
            ]))))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[toughness_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
                Filter::Colors(Colors::GREEN),
            ]))))],
        }),
    ])
    .card();
