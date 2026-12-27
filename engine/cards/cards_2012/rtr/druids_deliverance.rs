// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid's Deliverance {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt to you this turn. Populate. (Create a token that's
//! a copy of a creature token you control.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidsDeliverance
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Players(Players::You),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
        populate(),
    ]))])
    .card();
