// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Tanglewurm {3}{G}{G}
//! Creature — Wurm, 4/4
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Other green creatures you control have intimidate.
// End of the generated card header.
// Provisional (unread 923bf9ed699a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellowingTanglewurm
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
    })])
    .card();
