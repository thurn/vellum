// Generated from the card store by `just card header`: notes go below the end marker.
//! Drain the Well {2}{B/G}{B/G}
//! Sorcery
//!
//! Destroy target land. You gain 2 life.
// End of the generated card header.
// Provisional (unread 6dc10b73c5d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrainTheWell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
