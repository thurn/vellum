// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Trailblazer {2}{W}
//! Creature — Bird Soldier, 2/*
//!
//! Flying
//! Domain — Aven Trailblazer's toughness is equal to the number of basic land types among lands you
//! control.
// End of the generated card header.
// Provisional (unread a3c81c6dab9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenTrailblazer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ))],
    })
    .domain()])
    .card();
