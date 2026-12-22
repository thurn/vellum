// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Slag {3}{B}{R}
//! Creature — Horror, 9/9
//!
//! Trample
//! This creature gets -4/-4 for each card in your hand.
// End of the generated card header.
// Phase draft 4338b0452217: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadSlag
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                4,
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            ),
            &Amount::Times(
                4,
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            ),
            PtSigns::Minus,
        )],
    })])
    .card();
