// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Sunset {X}{G}
//! Instant
//!
//! Prevent all combat damage X target creatures would deal this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SereneSunset
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&prevent_all_combat_damage(target(), PreventSide::By))])
    .card();
