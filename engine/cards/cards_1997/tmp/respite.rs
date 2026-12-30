// Generated from the card store by `just card header`: notes go below the end marker.
//! Respite {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn. You gain 1 life for each attacking
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
])));

pub static CARD: CardDef = Printed::Respite
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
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
        ),
        Effect::GainLife {
            player: you(),
            amount: ATTACKERS,
        },
    ]))])
    .card();
