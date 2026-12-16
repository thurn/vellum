//! Library examples for combat keywords, trigger events, and granted nonmana ward.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// Bushido ([CR 702.45a](https://yawgatog.com/resources/magic-rules/#R70245a)) gives +1/+1 when
/// blocked until end of turn.
pub const BUSHIDO_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Bushido gives +1/+1 when blocked until end of turn")
            .battlefield(P0, &[names::SAMURAI_OF_THE_PALE_CURTAIN])
            .battlefield(P1, &[props::VANILLA.card])
            .library(P0, &[names::ISLAND; 3])
            .library(P1, &[names::ISLAND; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::SAMURAI_OF_THE_PALE_CURTAIN),
                THEM.chooses(DecisionKind::Blocker, props::VANILLA.card),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(names::SAMURAI_OF_THE_PALE_CURTAIN, 3, 3),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Battlefield, names::SAMURAI_OF_THE_PALE_CURTAIN, 1),
                THEM.has(Zone::Exile, props::VANILLA.card, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(names::SAMURAI_OF_THE_PALE_CURTAIN, 2, 2),
            ]),
    ];

/// Battle cry ([CR 702.91a](https://yawgatog.com/resources/magic-rules/#R70291a)) gives each other
/// attacking creature +1/+0 until end of turn.
pub const BATTLE_CRY_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Battle cry gives other attacking creatures +1/+0")
            .battlefield(P0, &[names::HERO_OF_BLADEHOLD, props::VANILLA.card])
            .library(P0, &[names::PLAINS])
            .library(P1, &[names::PLAINS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::HERO_OF_BLADEHOLD),
                ME.attacks_with(props::VANILLA.card),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: names::HERO_OF_BLADEHOLD,
                        ability: 0,
                    },
                ),
                Resolve,
                Resolve,
                ME.pt(names::HERO_OF_BLADEHOLD, 3, 4),
                ME.pt(props::VANILLA.card, 3, 1),
                ME.token_pt("Soldier Token", 2, 1),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(10),
            ]),
    ];

/// Undergrowth counts creature cards in the graveyard to boost power before fighting
/// ([CR 701.14](https://yawgatog.com/resources/magic-rules/#R70114)).
pub const UNDERGROWTH_FIGHT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Undergrowth boosts power so a 3/2 kills a 4/4 flier in a fight")
            .interaction(&[names::AIR_ELEMENTAL])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::FOREST; 2])
            .hand(P0, &[names::KRAUL_HARPOONER])
            .graveyard(P0, &[props::VANILLA.card; 2])
            .battlefield(P1, &[names::AIR_ELEMENTAL])
            .actions(&[
                ME.casts(names::KRAUL_HARPOONER),
                Resolve,
                ME.target_count(1),
                ME.yes(),
                THEM.has(Zone::Battlefield, names::AIR_ELEMENTAL, 0),
                THEM.has(Zone::Graveyard, names::AIR_ELEMENTAL, 1),
                ME.has(Zone::Graveyard, names::KRAUL_HARPOONER, 1),
            ]),
    ];

/// Inspired triggers when the creature becomes untapped.
pub const UNTAP_TRIGGER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Inspired triggers on untap to take the top card and lose its mana value")
            .interaction(&[names::LIGHTNING_BOLT])
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(names::PAIN_SEER).tapped()])
            .library(P0, &[names::LIGHTNING_BOLT, names::PLAINS, names::PLAINS])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Hand, names::LIGHTNING_BOLT, 1),
                ME.life(19),
                THEM.life(20),
            ]),
    ];

/// Magecraft triggers when casting an instant or sorcery spell and again when copying one
/// ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)).
pub const MAGECRAFT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Magecraft triggers on casting Fork and on the copy it creates")
            .interaction(&[names::LIGHTNING_BOLT, names::FORK])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::WITHERBLOOM_APPRENTICE,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P0, &[names::FORK])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .actions(&[
                THEM.casts(names::LIGHTNING_BOLT),
                THEM.targets_player(ME),
                ME.casts(names::FORK),
                Resolve,
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                Resolve,
                THEM.life(15),
                ME.life(19),
            ]),
    ];

/// Ward ([CR 702.21a](https://yawgatog.com/resources/magic-rules/#R70221a)) with a nonmana cost
/// granted to another creature lets the opponent pay life or have the spell countered.
pub const WARD_GRANT_SCENARIOS: &[Scenario] = &[
    Scenario::new("Granted nonmana ward lets the opponent pay 2 life to resolve removal")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::HEXING_SQUELCHER, props::VANILLA.card])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            THEM.casts(props::REMOVAL.card),
            THEM.targets(props::VANILLA.card),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.life(18),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, props::VANILLA.card, 1),
        ]),
    Scenario::new("Granted nonmana ward counters removal when the opponent declines to pay 2 life")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::HEXING_SQUELCHER, props::VANILLA.card])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            THEM.casts(props::REMOVAL.card),
            THEM.targets(props::VANILLA.card),
            stack(2),
            Resolve,
            THEM.no(),
            THEM.life(20),
            stack(0),
            ME.controls(props::VANILLA.card, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SAMURAI_OF_THE_PALE_CURTAIN, BUSHIDO_SCENARIOS),
    (names::HERO_OF_BLADEHOLD, BATTLE_CRY_SCENARIOS),
    (names::KRAUL_HARPOONER, UNDERGROWTH_FIGHT_SCENARIOS),
    (names::PAIN_SEER, UNTAP_TRIGGER_SCENARIOS),
    (names::WITHERBLOOM_APPRENTICE, MAGECRAFT_SCENARIOS),
    (names::HEXING_SQUELCHER, WARD_GRANT_SCENARIOS),
];
