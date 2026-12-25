// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Maro {4}{G}
//! Creature — Elemental, */*
//!
//! Domain — Territorial Maro's power and toughness are each equal to twice the number of basic land
//! types among lands you control.
// End of the generated card header.
// Provisional (unread c8422efd67ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialMaro
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Times(
                2,
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            ),
            &Amount::Times(
                2,
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            ),
        )],
    })
    .domain()])
    .card();
