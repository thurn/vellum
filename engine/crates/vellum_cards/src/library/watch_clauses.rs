//! Scenarios for targeting an opponent's creature with your spell or ability (Willbreaker),
//! creature cards leaving an opponent's or shared graveyard (Erebos's Titan), and
//! opponent-owned permanents put into a graveyard from the battlefield (Kothophed, Soul Hoarder).

use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::prelude::{
    Action, DecisionKind, ME, P0, P1, P2, Player, Resolve, Scenario, THEM, TurnStep, Zone,
    advance_to, stack,
};

use crate::{names, props};

const WILLBREAKER: &str = names::WILLBREAKER;
const TITAN: &str = names::EREBOSS_TITAN;
const KOTHOPHED: &str = names::KOTHOPHED_SOUL_HOARDER;

const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const BLUE_INSTANT: &str = props::INSTANT.card;

const GIANT_GROWTH: &str = names::GIANT_GROWTH;
const MISDIRECTION: &str = names::MISDIRECTION;
const LIGHTNING_BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
const TORMODS_CRYPT: &str = names::TORMODS_CRYPT;
const SCAVENGING_OOZE: &str = names::SCAVENGING_OOZE;
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const REST_IN_PEACE: &str = names::REST_IN_PEACE;

const PITCH_MISDIRECTION: Action = Action::Cast {
    player: P0,
    card: MISDIRECTION,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

pub const WILLBREAKER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Willbreaker triggers when your spell is retargeted onto an opponent's creature")
        .interaction(&[GIANT_GROWTH, MISDIRECTION])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::FOREST, WILLBREAKER, SAMBAR])
        .hand(P0, &[GIANT_GROWTH, MISDIRECTION, BLUE_INSTANT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(GIANT_GROWTH),
            ME.targets(SAMBAR),
            // Casting on our own creature did not trigger Willbreaker.
            stack(1),
            PITCH_MISDIRECTION,
            ME.has(Zone::Exile, BLUE_INSTANT, 1),
            ME.targets(BEARS),
            // Retargeting onto opponent's creature triggers Willbreaker.
            stack(2),
            Resolve, // Willbreaker trigger resolves first
            ME.controls(BEARS, 1),
            Resolve, // Giant Growth resolves
            ME.pt(BEARS, 5, 5),
        ]),
    Scenario::new("Willbreaker does not gain control if it leaves in response to its trigger")
        .interaction(&[GIANT_GROWTH, LIGHTNING_BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::FOREST, WILLBREAKER])
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .actions(&[
            ME.casts(GIANT_GROWTH),
            ME.targets(BEARS),
            stack(2),
            THEM.casts(LIGHTNING_BOLT),
            THEM.targets(WILLBREAKER),
            Resolve, // Bolt kills Willbreaker
            ME.has(Zone::Graveyard, WILLBREAKER, 1),
            Resolve, // Willbreaker's trigger resolves with source gone: no control change
            THEM.controls(BEARS, 1),
            THEM.pt(BEARS, 5, 5),
        ]),
    Scenario::new(
        "Willbreaker's control ends on theft and does not resume when Willbreaker returns",
    )
    .interaction(&[GIANT_GROWTH, ACT_OF_TREASON])
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[names::FOREST, WILLBREAKER])
    .hand(P0, &[GIANT_GROWTH])
    .battlefield(
        P1,
        &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, BEARS],
    )
    .hand(P1, &[ACT_OF_TREASON])
    .actions(&[
        ME.casts(GIANT_GROWTH),
        ME.targets(BEARS),
        Resolve, // Willbreaker trigger
        ME.controls(BEARS, 1),
        Resolve, // Giant Growth
        advance_to(2, TurnStep::PostcombatMain),
        THEM.casts(ACT_OF_TREASON),
        THEM.targets(WILLBREAKER),
        Resolve, // P1 steals Willbreaker; Willbreaker's control effect ends
        THEM.controls(WILLBREAKER, 1),
        THEM.controls(BEARS, 1),
        advance_to(3, TurnStep::PrecombatMain),
        // Act of Treason ended at cleanup; Willbreaker is back, Bears stays with P1.
        ME.controls(WILLBREAKER, 1),
        THEM.controls(BEARS, 1),
    ]),
];

pub const TITAN_SCENARIOS: &[Scenario] = &[
    Scenario::new("Erebos's Titan returns from graveyard with multiple departures pending")
        .interaction(&[TORMODS_CRYPT])
        .at(1, P0, TurnStep::PrecombatMain)
        .graveyard(P0, &[TITAN])
        .hand(P0, &[names::SWAMP, names::ISLAND])
        .battlefield(P0, &[TORMODS_CRYPT])
        .graveyard(P1, &[BEARS, SAMBAR])
        .actions(&[
            ME.activates(TORMODS_CRYPT, 0),
            ME.targets_player(THEM),
            Resolve, // Both Bears and Sambar leave P1's graveyard -> two Titan triggers
            THEM.has_cards(Zone::Graveyard, 0),
            ME.chooses(DecisionKind::TriggerOrder, TITAN),
            // First trigger: choose to discard Swamp, return Titan to hand.
            ME.yes(),
            ME.picks(names::SWAMP),
            ME.has(Zone::Hand, TITAN, 1),
            // Second trigger: even if we discard Island, Titan is no longer in the graveyard.
            ME.yes(),
            ME.picks(names::ISLAND),
            ME.has(Zone::Hand, TITAN, 1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
        ]),
    Scenario::new("Erebos's Titan triggers when a creature card leaves a shared graveyard")
        .interaction(&[SCAVENGING_OOZE])
        .shared()
        .at(1, P0, TurnStep::PrecombatMain)
        .shared_graveyard(&[TITAN, BEARS])
        .hand(P0, &[names::SWAMP])
        .battlefield(P0, &[names::FOREST, SCAVENGING_OOZE])
        .actions(&[
            ME.activates(SCAVENGING_OOZE, 0),
            ME.targets(BEARS),
            Resolve, // Bears leaves shared graveyard -> triggers for both players
            stack(2),
            // Active player P0's trigger goes on stack first, then P1's on top.
            // P1 has no cards in hand so P1's trigger resolves with no discard.
            Resolve,
            // Now P0's trigger resolves: discard Swamp, return Titan to P0's hand.
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, TITAN, 1),
        ]),
    // Ruling: "In a multiplayer game, the last ability won't trigger when a player with a creature
    // card in their graveyard leaves the game." It does trigger for each remaining opponent.
    super::multiplayer::POD
        .titled("Erebos's Titan ignores the graveyard of an opponent who leaves the game")
        .interaction(&[
            TORMODS_CRYPT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .graveyard(P0, &[TITAN])
        .hand(P0, &[names::SWAMP])
        .battlefield(P0, &[TORMODS_CRYPT])
        .graveyard(P1, &[BEARS])
        .graveyard(P2, &[SAMBAR])
        .actions(&[
            Action::Concede { player: P1 },
            stack(0),
            ME.has(Zone::Graveyard, TITAN, 1),
            ME.activates(TORMODS_CRYPT, 0),
            ME.targets_player(Player(P2)),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, TITAN, 1),
        ]),
    Scenario::new("Erebos's Titan has indestructible while opponents control no creatures")
        .interaction(&[LIGHTNING_BOLT, SHOCK])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[TITAN])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .actions(&[
            THEM.casts(LIGHTNING_BOLT),
            THEM.targets(TITAN),
            Resolve,
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(TITAN),
            // 5 damage marked, but opponents control no creatures -> indestructible.
            ME.controls(TITAN, 1),
        ]),
];

pub const KOTHOPHED_SCENARIOS: &[Scenario] = &[
    Scenario::new("Kothophed triggers on opponent-owned tokens and stolen permanents")
        .interaction(&[RAISE_THE_ALARM, CONTROL_MAGIC, SHOCK])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                KOTHOPHED,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[CONTROL_MAGIC, SHOCK, SHOCK])
        .library(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[names::PLAINS, names::PLAINS, BEARS])
        .hand(P1, &[RAISE_THE_ALARM])
        .actions(&[
            // Steal opponent's Bears with Control Magic.
            ME.casts(CONTROL_MAGIC),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            // Kill the stolen Bears (owned by P1, controlled by P0): triggers Kothophed.
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve, // Shock kills Bears; Kothophed triggers
            Resolve, // Draw 1, lose 1 life
            ME.life(19),
            ME.has_cards(Zone::Hand, 2),
            // Opponent creates two Soldier tokens.
            ME.passes(),
            THEM.casts(RAISE_THE_ALARM),
            Resolve,
            // Kill one opponent-owned token: triggers Kothophed.
            ME.casts(SHOCK),
            ME.targets("Soldier Token"),
            Resolve,
            Resolve,
            ME.life(18),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Kothophed does not trigger when a replacement effect exiles instead")
        .interaction(&[REST_IN_PEACE, SHOCK])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[KOTHOPHED, names::MOUNTAIN, REST_IN_PEACE])
        .hand(P0, &[SHOCK])
        .library(P0, &[names::SWAMP])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve, // Bears is exiled by Rest in Peace, never enters graveyard
            THEM.has(Zone::Exile, BEARS, 1),
            ME.life(20),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WILLBREAKER, WILLBREAKER_SCENARIOS),
    (TITAN, TITAN_SCENARIOS),
    (KOTHOPHED, KOTHOPHED_SCENARIOS),
];
