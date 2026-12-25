// Generated from the card store by `just card header`: notes go below the end marker.
//! Star-Crowned Stag {3}{W}
//! Creature — Elk, 3/3
//!
//! Whenever this creature attacks, tap target creature defending player controls.
// End of the generated card header.
// Provisional (unread bfc00158e2bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarCrownedStag
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::Tap(target()))])
    .card();
