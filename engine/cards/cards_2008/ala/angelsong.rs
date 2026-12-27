// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelsong {1}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Angelsong
    .abilities(&[
        Ability::spell().effect(&prevent_damage(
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
        Ability::cycling(mana("{2}")),
    ])
    .card();
