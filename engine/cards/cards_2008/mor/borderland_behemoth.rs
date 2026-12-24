// Generated from the card store by `just card header`: notes go below the end marker.
//! Borderland Behemoth {5}{R}{R}
//! Creature — Giant Warrior, 4/4
//!
//! Trample
//! This creature gets +4/+4 for each other Giant you control.
// End of the generated card header.
// Provisional (unread a42c962681da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorderlandBehemoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                4,
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Giant),
                    Filter::Whose(&Players::You),
                ])))),
            ),
            &Amount::Times(
                4,
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Giant),
                    Filter::Whose(&Players::You),
                ])))),
            ),
            PtSigns::Plus,
        )],
    })])
    .card();
