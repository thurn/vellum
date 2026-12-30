// Generated from the card store by `just card header`: notes go below the end marker.
//! Glistening Sphere {3}
//! Artifact
//!
//! This artifact enters tapped.
//! When this artifact enters, proliferate.
//! {T}: Add one mana of any color.
//! Corrupted — {T}: Add three mana of any one color. Activate only if an opponent has three or more
//! poison counters.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::GlisteningSphere
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&Effect::Proliferate),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::tap_for_mana(ManaSet::any_color(3))
            .only_if(&CORRUPTED)
            .corrupted(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPHERE: &str = Card::GlisteningSphere;

    const fn poisoned(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Glistening Sphere makes one mana with two poison counters on each opponent")
            .seats(3)
            .interaction(&[Card::BallLightning])
            .battlefield(P0, &[SPHERE])
            .player_counters(P1, &[poisoned(2)])
            .player_counters(P2, &[poisoned(2)])
            .hand(P0, &[Card::BallLightning, Card::Forest])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: Card::BallLightning,
                available: false,
            })]),
        Scenario::new("Glistening Sphere makes three of one color once corrupted")
            .interaction(&[Card::BallLightning])
            .battlefield(P0, &[SPHERE])
            .player_counters(P1, &[poisoned(3)])
            .hand(P0, &[Card::BallLightning])
            .actions(&[
                ME.casts(Card::BallLightning),
                stack(1),
                Resolve,
                ME.controls(Card::BallLightning, 1),
            ]),
    ];
}
