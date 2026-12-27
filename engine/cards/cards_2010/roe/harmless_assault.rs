// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmless Assault {2}{W}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn by attacking creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmlessAssault
    .abilities(&[Ability::spell().effect(&prevent_all_combat_damage(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        PreventSide::By,
    ))])
    .card();
