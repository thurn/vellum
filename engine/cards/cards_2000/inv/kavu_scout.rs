// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Scout {2}{R}
//! Creature — Kavu Scout, 0/2
//!
//! Domain — This creature gets +1/+0 for each basic land type among lands you control.
// End of the generated card header.
// Provisional (unread 2a7c636cfb76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuScout
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })
    .domain()])
    .card();
