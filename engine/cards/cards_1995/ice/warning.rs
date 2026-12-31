// Generated from the card store by `just card header`: notes go below the end marker.
//! Warning {W}
//! Instant
//!
//! Prevent all combat damage that would be dealt by target attacking creature this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Warning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])))
        .effect(&prevent_all_combat_damage(target(), PreventSide::By))])
    .card();
