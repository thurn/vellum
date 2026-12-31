// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Cloud {1}{G}{G}
//! Instant
//!
//! Tap all blocking creatures. Prevent all combat damage that would be dealt this turn. Each
//! attacking creature and each blocking creature doesn't untap during its controller's next untap
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLOCKERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Blocking,
]));

const IN_COMBAT: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
]));

pub static CARD: CardDef = Printed::SporeCloud
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Tap(BLOCKERS),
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
        skip_next_untap(IN_COMBAT),
    ]))])
    .card();
