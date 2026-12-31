// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast, Erudite Aerialist {3}{G/U}
//! Legendary Creature — Mutant Scientist Hero, 3/3
//!
//! As long as you've put one or more +1/+1 counters on Beast this turn, he has flying.
//! Whenever Beast deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastEruditeAerialist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Is(
                Objects::This,
                Filter::PutPlusOneCounterOnThisTurn,
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEAST: &str = Card::BeastEruditeAerialist;
    /// "{3}{W}: Put a +1/+1 counter on target creature."
    const SENTINELS: &str = Card::HighSentinelsOfArashin;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // The potential blocker has neither flying nor reach, so its controller is not asked.
        Scenario::new("Beast flies on the turn you put a +1/+1 counter on him")
            .interaction(&[SENTINELS])
            .battlefield(P0, &[BEAST, SENTINELS, PLAINS, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(SENTINELS, 1),
                ME.targets(BEAST),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEAST),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        Scenario::new("A counter from an earlier turn does not let Beast fly")
            .permanents(
                P0,
                &[Permanent::new(BEAST).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(BEAST),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("A +1/+1 counter that an opponent puts on Beast does not let him fly")
            .interaction(&[SENTINELS])
            .battlefield(P0, &[BEAST])
            .battlefield(
                P1,
                &[SENTINELS, Prop::Vanilla, PLAINS, PLAINS, PLAINS, PLAINS],
            )
            .actions(&[
                THEM.activates(SENTINELS, 1),
                THEM.targets(BEAST),
                ME.counters(BEAST, CounterKind::PlusOne, 1),
                ME.attacks_with(BEAST),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("Battlegrowth on Beast, Erudite Aerialist gives it flying")
            .interaction(&[Card::Battlegrowth])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::BeastEruditeAerialist, Card::Forest])
            .hand(P0, &[Card::Battlegrowth])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::Battlegrowth),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Beast, Erudite Aerialist"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(18),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            1_125_899_906_842_624,
                            4_503_599_627_370_496,
                            288_230_376_151_711_744,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(256),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((4, 4)),
                    },
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Beast, Erudite Aerialist"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(18),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            1_125_899_906_842_624,
                            4_503_599_627_370_496,
                            288_230_376_151_711_744,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((4, 4)),
                    },
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::BeastEruditeAerialist,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];
}
