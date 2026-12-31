// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling the Pilgrim {1}{R}
//! Legendary Creature — Elemental Shaman, 1/1
//!
//! {1}{R}: Put a +1/+1 counter on Ashling. If this is the third time this ability has resolved this
//! turn, remove all +1/+1 counters from Ashling, and it deals that much damage to each creature and
//! each player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshlingThePilgrim
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &sequence(&[
                    remove_all_counters_of_kind_from_this(CounterKind::PlusOne),
                    Effect::DealDamage {
                        to: Recipients::Both(Players::EachPlayer, permanents(creature())),
                        amount: Amount::ThatMany,
                    },
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A countered Ashling activation doesn't count toward the third resolution")
            .interaction(&[Card::Squelch, Card::VolcanicIsland])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::AshlingThePilgrim,
                ],
            )
            .hand(P0, &[Card::Squelch])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AshlingThePilgrim, 0),
                Action::activate(P0, Card::AshlingThePilgrim, 0),
                Action::cast(P0, Card::Squelch),
                Action::choose(P0, DecisionKind::Target, Card::AshlingThePilgrim),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::AshlingThePilgrim, 0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AshlingThePilgrim,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AshlingThePilgrim,
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
            ]),
        Scenario::new("A blinked Ashling counts its activation resolutions anew")
            .interaction(&[Card::Cloudshift, Card::Plateau])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::AshlingThePilgrim,
                ],
            )
            .hand(P0, &[Card::Cloudshift])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AshlingThePilgrim, 0),
                Action::pass(P0),
                Action::cast(P0, Card::Cloudshift),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::AshlingThePilgrim, 0),
                Action::activate(P0, Card::AshlingThePilgrim, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AshlingThePilgrim,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AshlingThePilgrim,
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
            ]),
    ];
}
