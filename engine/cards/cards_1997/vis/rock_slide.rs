// Generated from the card store by `just card header`: notes go below the end marker.
//! Rock Slide {X}{R}
//! Instant
//!
//! Rock Slide deals X damage divided as you choose among any number of target attacking or blocking
//! creatures without flying.
// End of the generated card header.
// Provisional (unread c3fad7cf8eff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockSlide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&deal_x_divided())])
    .card();
