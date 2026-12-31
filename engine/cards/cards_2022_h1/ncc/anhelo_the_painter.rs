// Generated from the card store by `just card header`: notes go below the end marker.
//! Anhelo, the Painter {U}{B}{R}
//! Legendary Creature — Vampire Assassin, 1/3
//!
//! Deathtouch
//! The first instant or sorcery spell you cast each turn has casualty 2. (As you cast that spell,
//! you may sacrifice a creature with power 2 or greater. When you do, copy the spell and you may
//! choose new targets for the copy.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnheloThePainter
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::rule_change(&RuleChange::first_spell_has_casualty(
            instant_or_sorcery(),
            2,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANHELO: &str = Card::AnheloThePainter;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Prop::GreenCreature;

    /// `P0` casts a Bolt and pays its casualty cost.
    const PAYS_CASUALTY: Action = Action::Cast {
        player: P0,
        card: BOLT,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the first instant of a turn is copied for a sacrificed creature")
            .interaction(&[BOLT])
            .battlefield(P0, &[ANHELO, BEARS, Card::Mountain, Card::Mountain])
            .hand(P0, &[BOLT, BOLT])
            .actions(&[
                PAYS_CASUALTY,
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, BEARS, 1),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
                // The second instant of the turn has no casualty.
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(11),
            ]),
        Scenario::new("the first instant of another player's turn has casualty")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ANHELO, BEARS, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                PAYS_CASUALTY,
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
        Scenario::new("the instant face of Flamescroll Celebrant pays Anhelo's casualty")
            .interaction(&[Card::AetherwindBasker, Card::FlamescrollCelebrant])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnheloThePainter,
                    Card::Plains,
                    Card::Plains,
                    Card::AetherwindBasker,
                ],
            )
            .hand(P0, &[Card::FlamescrollCelebrant])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Card::FlamescrollCelebrant,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AetherwindBasker,
                    count: 0,
                }),
            ]),
        Scenario::new("the creature face of Flamescroll Celebrant gets no casualty from Anhelo")
            .interaction(&[Card::AetherwindBasker, Card::FlamescrollCelebrant])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnheloThePainter,
                    Card::Mountain,
                    Card::Mountain,
                    Card::AetherwindBasker,
                ],
            )
            .hand(P0, &[Card::FlamescrollCelebrant])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::FlamescrollCelebrant),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AetherwindBasker,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::FlamescrollCelebrant,
                    count: 1,
                }),
            ]),
        Scenario::new("an opponent's Lightning Bolt gets no casualty from Anhelo")
            .interaction(&[Card::AetherwindBasker, Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::AnheloThePainter])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::AetherwindBasker,
                    Card::AetherwindBasker,
                ],
            )
            .hand(P1, &[Card::LightningBolt, Card::LightningBolt])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, Card::LightningBolt),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::cast(P1, Card::LightningBolt),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 14,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::AetherwindBasker,
                    count: 2,
                }),
            ]),
        Scenario::new("Anhelo gives an artifact spell no casualty")
            .interaction(&[Card::AetherwindBasker, Card::SolRing])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnheloThePainter,
                    Card::Mountain,
                    Card::AetherwindBasker,
                ],
            )
            .hand(P0, &[Card::SolRing])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SolRing),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SolRing,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AetherwindBasker,
                    count: 1,
                }),
            ]),
    ];
}
