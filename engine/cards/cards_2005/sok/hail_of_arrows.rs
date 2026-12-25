// Generated from the card store by `just card header`: notes go below the end marker.
//! Hail of Arrows {X}{W}
//! Instant
//!
//! Hail of Arrows deals X damage divided as you choose among any number of target attacking
//! creatures.
// End of the generated card header.
// Provisional (unread 769e90d55149, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HailOfArrows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&deal_x_divided())])
    .card();
