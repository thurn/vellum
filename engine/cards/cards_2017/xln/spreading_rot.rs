// Generated from the card store by `just card header`: notes go below the end marker.
//! Spreading Rot {4}{B}
//! Sorcery
//!
//! Destroy target land. Its controller loses 2 life.
// End of the generated card header.
// Provisional (unread b6842610f87c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpreadingRot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .card();
