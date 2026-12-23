// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Flan {4}{U}{U}
//! Creature — Elemental Ooze, 5/4
//!
//! When this creature enters, tap target artifact or creature an opponent controls. Put a stun
//! counter on it. (If a permanent with a stun counter would become untapped, remove one from it
//! instead.)
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceFlan
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();
