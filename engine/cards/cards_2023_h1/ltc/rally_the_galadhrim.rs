// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Galadhrim {2}{G}{U}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Provisional (unread 3a35070249b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyTheGaladhrim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Conspire])
    .card();
