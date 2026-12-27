// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoke Teller {1}{G}
//! Creature — Human Shaman, 2/2
//!
//! {1}{U}: Look at target face-down creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmokeTeller
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::FaceDown]),
        ))
        .effect(&look_at(you(), target()))])
    .card();
