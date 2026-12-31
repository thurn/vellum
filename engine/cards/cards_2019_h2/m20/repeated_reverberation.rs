// Generated from the card store by `just card header`: notes go below the end marker.
//! Repeated Reverberation {2}{R}{R}
//! Instant
//!
//! When you next cast an instant spell, cast a sorcery spell, or activate a loyalty ability this
//! turn, copy that spell or ability twice. You may choose new targets for the copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Activate a loyalty ability", the event joined to the casting of an instant or sorcery.
static LOYALTY: Trigger = Trigger::activates_loyalty(Players::You, Filter::Any).next_this_turn();

pub static CARD: CardDef = Printed::RepeatedReverberation
    .abilities(&[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(
            &Trigger::casts(Players::You, instant_or_sorcery())
                .next_this_turn()
                .also(&LOYALTY),
        )
        .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANDRA: &str = Card::ChandraNovicePyromancer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Repeated Reverberation copies the next instant twice, and only that one")
            .interaction(&[Card::LightningBolt])
            .hand(
                P0,
                &[
                    Card::RepeatedReverberation,
                    Card::LightningBolt,
                    Card::LightningBolt,
                ],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::RepeatedReverberation),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                THEM.life(11),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                THEM.life(8),
            ]),
        Scenario::new("Repeated Reverberation copies a loyalty ability twice")
            .interaction(&[CHANDRA])
            .hand(P0, &[Card::RepeatedReverberation])
            .battlefield(
                P0,
                &[
                    CHANDRA,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::RepeatedReverberation),
                Resolve,
                ME.activates(CHANDRA, 2),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
        Scenario::new("Repeated Reverberation copies an instant twice")
            .interaction(&[Card::SoothingBalm])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::SoothingBalm, Card::RepeatedReverberation])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::RepeatedReverberation),
                Action::pass(P0),
                Action::cast(P0, Card::SoothingBalm),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::SoothingBalm),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::RepeatedReverberation),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 30,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 25,
                }),
            ]),
        Scenario::new("Repeated Reverberation copies Ajani Goldmane's ability twice")
            .interaction(&[Card::AjaniGoldmane])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::AjaniGoldmane, Card::RepeatedReverberation])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::AjaniGoldmane),
                Action::cast(P0, Card::RepeatedReverberation),
                Action::activate(P0, Card::AjaniGoldmane, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AjaniGoldmane,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::RepeatedReverberation),
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AjaniGoldmane,
                    kind: CounterKind::Loyalty,
                    count: 5,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 26,
                }),
            ]),
    ];
}
