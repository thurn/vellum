// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Frog {G}
//! Creature — Frog, 1/1
//!
//! Sacrifice this creature: Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (unread e1a1c382aae9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SporeFrog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&prevent_damage(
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
