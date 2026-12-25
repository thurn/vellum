// Generated from the card store by `just card header`: notes go below the end marker.
//! Leery Fogbeast {2}{G}
//! Creature — Beast, 4/2
//!
//! Whenever this creature becomes blocked, prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (unread 0bb562ef957b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeeryFogbeast
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        )),
    ])
    .card();
