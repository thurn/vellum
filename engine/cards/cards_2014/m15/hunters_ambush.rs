// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Ambush {2}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt by nongreen creatures this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersAmbush
    .abilities(&[Ability::spell().effect(&prevent_all_combat_damage(
        permanents(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Colors(Colors::GREEN)),
        ])),
        PreventSide::By,
    ))])
    .card();
