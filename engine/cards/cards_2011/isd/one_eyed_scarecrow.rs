// Generated from the card store by `just card header`: notes go below the end marker.
//! One-Eyed Scarecrow {3}
//! Artifact Creature — Scarecrow, 2/3
//!
//! Defender
//! Creatures with flying your opponents control get -1/-0.
// End of the generated card header.
// Provisional (unread eafa2ed1e4c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneEyedScarecrow
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, 0)],
    })])
    .card();
