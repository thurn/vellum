// Generated from the card store by `just card header`: notes go below the end marker.
//! Pistus Strike {2}{G}
//! Instant
//!
//! Destroy target creature with flying. Its controller gets a poison counter.
// End of the generated card header.
// Provisional (unread ff26bdec19a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PistusStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            add_player_counters(controller_of(target()), CounterKind::Poison, 1),
        ]))])
    .card();
