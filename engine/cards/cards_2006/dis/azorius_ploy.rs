// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Ploy {1}{W}{W}{U}
//! Instant
//!
//! Prevent all combat damage target creature would deal this turn.
//! Prevent all combat damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusPloy
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&sequence(&[
            prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            ),
            prevent_damage(
                Recipients::Permanents(nth_target(1)),
                Prevention::All,
                None,
                PreventSide::To,
                true,
            ),
        ]))])
    .card();
