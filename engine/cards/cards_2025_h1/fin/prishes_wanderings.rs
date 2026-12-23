// Generated from the card store by `just card header`: notes go below the end marker.
//! Prishe's Wanderings {2}{G}
//! Instant
//!
//! Search your library for a basic land card or Town card, put it onto the battlefield tapped, then
//! shuffle. When you search your library this way, put a +1/+1 counter on target creature you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrishesWanderings
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            search(
                you(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Filter::Subtype(Subtype::Town),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            reflexive_always(1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
