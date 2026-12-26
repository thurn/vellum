// Generated from the card store by `just card header`: notes go below the end marker.
//! Thwart the Enemy {2}{G}
//! Instant
//!
//! Prevent all damage that would be dealt this turn by creatures your opponents control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThwartTheEnemy
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Prevention::All,
        None,
        PreventSide::By,
        false,
    ))])
    .card();
