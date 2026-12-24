// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Fight {1}{R/G}
//! Instant
//!
//! Target creature you control fights another target creature. (Each deals damage equal to its
//! power to the other.)
// End of the generated card header.
// Provisional (unread e0a0aeeb7565, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitFight
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::creature().distinct(),
        ])
        .effect(&fight(target(), nth_target(1)))])
    .card();
