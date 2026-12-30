// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrosity of the Lake {4}{U}
//! Legendary Creature — Kraken, 4/6
//!
//! When Monstrosity of the Lake enters, you may pay {5}. If you do, tap all creatures your
//! opponents control, then put a stun counter on each of those creatures. (If a permanent with a
//! stun counter would become untapped, remove one from it instead.)
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const THEIRS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::MonstrosityOfTheLake
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{5}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::Tap(THEIRS),
                    add_counters(THEIRS, CounterKind::Stun, 1),
                ]),
            ),
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
