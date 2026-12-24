// Generated from the card store by `just card header`: notes go below the end marker.
//! Accelerated Mutation {3}{G}{G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn, where X is the greatest mana value among
//! permanents you control.
// End of the generated card header.
// Provisional (unread 0c33d629452e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcceleratedMutation
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
                &Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
