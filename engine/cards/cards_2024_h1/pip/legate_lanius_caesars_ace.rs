// Generated from the card store by `just card header`: notes go below the end marker.
//! Legate Lanius, Caesar's Ace {2}{B}{R}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Decimate — When Legate Lanius enters, each opponent sacrifices a tenth of the creatures they
//! control of their choice, rounded up.
//! Whenever an opponent sacrifices a creature, put a +1/+1 counter on Legate Lanius.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegateLaniusCaesarsAce
    .abilities(&[
        when_enters(&sacrifice_fraction(
            Players::EachOpponent,
            creature(),
            &Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, creature())),
            10,
            true,
        )),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachOpponent,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Decimate")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEGATE: &str = Card::LegateLaniusCaesarsAce;
    const BEARS: &str = Card::GrizzlyBears;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P0, TurnStep::PrecombatMain)
            .hand(P0, &[LEGATE])
            .battlefield(
                P0,
                &[Card::Swamp, Card::Swamp, Card::Mountain, Card::Mountain],
            )
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Legate Lanius makes an opponent with ten creatures sacrifice one")
            .battlefield(P1, &[BEARS; 10])
            .actions(&[
                ME.casts(LEGATE),
                Resolve,
                Resolve,
                Resolve,
                THEM.controls(BEARS, 9),
                ME.counters(LEGATE, CounterKind::PlusOne, 1),
            ]),
        setup("Legate Lanius makes an opponent with eleven creatures sacrifice two")
            .battlefield(P1, &[BEARS; 11])
            .actions(&[
                ME.casts(LEGATE),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                THEM.controls(BEARS, 9),
                ME.counters(LEGATE, CounterKind::PlusOne, 2),
            ]),
        setup("Legate Lanius makes an opponent with no creatures sacrifice none").actions(&[
            ME.casts(LEGATE),
            Resolve,
            Resolve,
            stack(0),
            ME.counters(LEGATE, CounterKind::PlusOne, 0),
        ]),
    ];
}
