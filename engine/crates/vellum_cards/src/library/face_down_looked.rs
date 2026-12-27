//! Who may look at a face-down permanent besides its controller
//! ([CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)): a permission that lasts as
//! long as a permanent does, and one look at the face-down creatures in combat.

use vellum_card::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DREAD: &str = names::MANIFEST_DREAD;
const FOOTAGE: &str = names::FOUND_FOOTAGE;
/// "You may look at each face-down creature that's attacking or blocking."
const WIND: &str = names::REVEALING_WIND;
const SUMMONS: &str = names::SOUL_SUMMONS;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

/// "You may look at face-down creatures your opponents control any time." What a player may look
/// at is no part of a scenario's assertions: `vellum_rules_tests`' `face_down_effects` reads it.
/// This one plays an opponent's face-down creature beside the artifact.
pub const LOOKED_AT: &[Scenario] =
    &[
        Scenario::new("Found Footage is on the battlefield as an opponent manifests a creature")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[DREAD])
            .battlefield(P0, &[FOOTAGE])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[DREAD])
            .library(P1, &[VANILLA, INSTANT, ISLAND])
            .actions(&[
                THEM.casts(DREAD),
                Resolve,
                THEM.picks(VANILLA),
                THEM.face_down(VANILLA, 1),
                THEM.pt(VANILLA, 2, 2),
            ]),
    ];

/// "Prevent all combat damage that would be dealt this turn. You may look at each face-down
/// creature that's attacking or blocking."
pub const LOOKED_AT_IN_COMBAT: &[Scenario] = &[
    Scenario::new("Revealing Wind looks at a face-down attacker and prevents its damage")
        .at(1, P1, TurnStep::PrecombatMain)
        .permanents(P1, &[Permanent::new(VANILLA).manifested()])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WIND])
        .actions(&[
            ME.passes(),
            ME.passes(),
            THEM.attacks_with(VANILLA),
            ME.casts(WIND),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.face_down(VANILLA, 1),
            ME.life(20),
        ]),
    Scenario::new("Revealing Wind's look may be declined and the damage is still prevented")
        .at(1, P1, TurnStep::PrecombatMain)
        .permanents(P1, &[Permanent::new(VANILLA).manifested()])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WIND])
        .actions(&[
            ME.passes(),
            ME.passes(),
            THEM.attacks_with(VANILLA),
            ME.casts(WIND),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    Scenario::new("Revealing Wind prevents an attacker's damage with nothing face down")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[BEARS])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WIND])
        .actions(&[
            ME.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            ME.casts(WIND),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    // Manifested in the game rather than set up face down, so that XMage and Forge can play it.
    Scenario::new("Revealing Wind looks at a manifested blocker and neither creature dies")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[SUMMONS])
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[WIND])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[SUMMONS])
        .library(P1, &[VANILLA, ISLAND])
        .actions(&[
            THEM.casts(SUMMONS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, VANILLA),
            ME.casts(WIND),
            Resolve,
            ME.yes(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.controls(BEARS, 1),
            THEM.face_down(VANILLA, 1),
        ]),
    // A face-down creature out of combat and a face-up attacker: nothing to look at.
    Scenario::new("Revealing Wind asks nothing with no face-down creature in combat")
        .at(1, P1, TurnStep::PrecombatMain)
        .permanents(
            P1,
            &[Permanent::new(BEARS), Permanent::new(VANILLA).manifested()],
        )
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WIND])
        .actions(&[
            ME.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            ME.casts(WIND),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(FOOTAGE, LOOKED_AT), (WIND, LOOKED_AT_IN_COMBAT)];
