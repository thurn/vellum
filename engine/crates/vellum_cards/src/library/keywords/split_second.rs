//! Split second ([CR 702.61](https://yawgatog.com/resources/magic-rules/#R70261)).

use vellum_engine::Zone;
use vellum_engine::card::{Colors, ManaColor};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

/// While Krosan Grip is on the stack, its target's controller, holding Counterspell with two
/// untapped Islands, may only pass
/// ([CR 702.61a](https://yawgatog.com/resources/magic-rules/#R70261a)): "As long as this spell
/// is on the stack, players can't cast other spells or activate abilities that aren't mana
/// abilities." Grip resolves and destroys the artifact, and Counterspell stays in hand. With
/// a spell under Grip, the opponent may counter that spell once Grip has resolved (ruling:
/// "After a spell with split second resolves (or otherwise leaves the stack), players may
/// again cast spells and activate abilities before the next object on the stack resolves.").
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Krosan Grip: the opponent can't respond, and the artifact is destroyed")
        .battlefield(P0, &[names::FOREST; 3])
        .hand(P0, &[names::KROSAN_GRIP])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, props::ARTIFACT.card])
        .hand(P1, &[props::INSTANT.card])
        .actions(&[
            ME.casts(names::KROSAN_GRIP),
            // Passing is all either player may do (beside tapping lands for mana), so Grip
            // resolves with no priority stop.
            THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            THEM.has(Zone::Hand, props::INSTANT.card, 1),
            ME.has(Zone::Graveyard, names::KROSAN_GRIP, 1),
        ]),
    Scenario::new("Krosan Grip: once it resolves, the spell under it can be countered")
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::PLAINS,
                props::ARTIFACT.card,
            ],
        )
        .hand(P0, &[names::KROSAN_GRIP, props::SORCERY.card])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, props::VANILLA.card])
        .hand(P1, &[props::INSTANT.card])
        .actions(&[
            ME.casts(props::SORCERY.card),
            ME.casts(names::KROSAN_GRIP),
            Resolve,
            ME.has(Zone::Graveyard, names::KROSAN_GRIP, 1),
            ME.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            // Oust is still on the stack, and the opponent may now cast Counterspell on it.
            ME.passes(),
            // Counterspell resolves at once: neither player can respond to it.
            THEM.casts(props::INSTANT.card),
            ME.has(Zone::Graveyard, props::SORCERY.card, 1),
            THEM.controls(props::VANILLA.card, 1),
            THEM.has(Zone::Graveyard, props::INSTANT.card, 1),
        ]),
];

pub const MANA_ABILITY_IN_RESPONSE: &[Scenario] =
    &[
        Scenario::new("Lion's Eye Diamond can be activated in response to Wipe Away")
            .interaction(&[names::LIONS_EYE_DIAMOND])
            .battlefield(P0, &[names::ISLAND; 3])
            .hand(P0, &[names::WIPE_AWAY])
            .battlefield(P1, &[names::LIONS_EYE_DIAMOND])
            .hand(P1, &[names::PLAINS])
            .actions(&[
                ME.casts(names::WIPE_AWAY),
                ME.targets(names::LIONS_EYE_DIAMOND),
                THEM.activates(names::LIONS_EYE_DIAMOND, 0),
                THEM.chooses_color(Colors::BLUE),
                THEM.mana(ManaColor::Blue, 3),
                THEM.has(Zone::Graveyard, names::LIONS_EYE_DIAMOND, 1),
                THEM.has(Zone::Graveyard, names::PLAINS, 1),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, names::WIPE_AWAY, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::KROSAN_GRIP, SCENARIOS),
    (names::WIPE_AWAY, MANA_ABILITY_IN_RESPONSE),
];
