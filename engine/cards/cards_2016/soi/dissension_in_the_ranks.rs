// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissension in the Ranks {3}{R}{R}
//! Instant
//!
//! Target blocking creature fights another target blocking creature.
// End of the generated card header.
// Provisional (unread 73c40c08c900, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DissensionInTheRanks
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            )
            .distinct(),
        ])
        .effect(&fight(target(), nth_target(1)))])
    .card();
