// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Soulgazer {3}{W}{W}
//! Creature — Bird Cleric, 3/3
//!
//! Flying
//! {2}{W}: Look at target face-down creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenSoulgazer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::FaceDown]),
        ))
        .effect(&look_at(you(), target()))])
    .card();
