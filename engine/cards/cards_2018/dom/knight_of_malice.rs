// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Malice {1}{B}
//! Creature — Human Knight, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Hexproof from white (This creature can't be the target of white spells or abilities your
//! opponents control.)
//! This creature gets +1/+0 as long as any player controls a white permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfMalice
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HEXPROOF_FROM_WHITE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&permanents(Filter::Colors(Colors::WHITE)))),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
