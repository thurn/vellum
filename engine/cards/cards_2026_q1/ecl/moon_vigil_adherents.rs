// Generated from the card store by `just card header`: notes go below the end marker.
//! Moon-Vigil Adherents {2}{G}{G}
//! Creature — Elf Druid, 0/0
//!
//! Trample
//! This creature gets +1/+1 for each creature you control and each creature card in your graveyard.
// End of the generated card header.
// Provisional (unread b8670d08e048, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonVigilAdherents
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            ),
            &Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            ),
            PtSigns::Plus,
        )],
    })])
    .card();
