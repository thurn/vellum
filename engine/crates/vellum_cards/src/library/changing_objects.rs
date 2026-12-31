//! What survives a change of controller, characteristics or zone during resolution and combat.

use crate::names::{
    ABDUCTION, ALPINE_GRIZZLY, AVACYNIAN_MISSIONARIES, BARBARIAN_HORDE, BLADE_OF_THE_SIXTH_PRIDE,
    BLIGHTSTEEL_COLOSSUS, BLOOD_TYRANT, CARBONIZE, CARNAGE_TYRANT, CHAIN_LIGHTNING, COLOSSAL_WHALE,
    DURKWOOD_BOARS, EIDOLON_OF_BLOSSOMS, EXPEDITION_ENVOY, FERAL_KRUSHOK, FOREST,
    GROTHAMA_ALL_DEVOURING, HUMBLE, HYDROSURGE, INVENTORS_FAIR, ISLAND, JOURNEY_TO_NOWHERE,
    KRARK_CLAN_IRONWORKS, LAZAV_DIMIR_MASTERMIND, LEYLINE_OF_THE_VOID, LIVING_INFERNO, MOONMIST,
    MOUNTAIN, NISSAS_CHOSEN, PILLAR_OF_FLAME, PLAINS, POWERSTONE_SHARD, REDWOOD_TREEFOLK,
    RESEARCH_THE_DEEP, SAKASHIMA_THE_IMPOSTOR, SAMURAI_OF_THE_PALE_CURTAIN, SCENT_OF_NIGHTSHADE,
    SOUL_SUMMONS, SPIDER_UMBRA, SUDDEN_SHOCK, THOUGHT_SCOUR, TURN_AGAINST, TURN_BURN,
};
use vellum_card::{DecisionKind, FaceIx, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

const WHALE: Scenario = Scenario::new("Colossal Whale's owner loses")
    .seats(3)
    .life(P0, 1)
    .battlefield(P0, &[COLOSSAL_WHALE, PLAINS])
    .battlefield(P1, &[BLADE_OF_THE_SIXTH_PRIDE])
    .battlefield(P2, &[MOUNTAIN])
    .hand(P2, &[PILLAR_OF_FLAME])
    .library(P1, &[PLAINS; 3])
    .library(P2, &[MOUNTAIN; 3]);

const COLOSSAL_WHALE_TEST: &[Scenario] = &[WHALE
    .titled("A phased-in Whale returns its prey when its owner loses")
    .interaction(&[BLADE_OF_THE_SIXTH_PRIDE, PILLAR_OF_FLAME])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(COLOSSAL_WHALE),
        ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Resolve,
        ME.yes(),
        advance_to(3, TurnStep::PrecombatMain),
        ME.controls(COLOSSAL_WHALE, 1),
        THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
        Player(P2).casts(PILLAR_OF_FLAME),
        Player(P2).targets_player(ME),
        Resolve,
        THEM.controls(BLADE_OF_THE_SIXTH_PRIDE, 1),
        THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 0),
    ])];

// CR 603.10
const EIDOLON_OF_BLOSSOMS_TEST: &[Scenario] =
    &[
        Scenario::new("Abduction gives the constellation draw to the new controller")
            .interaction(&[ABDUCTION])
            .battlefield(P0, &[ISLAND; 4])
            .battlefield(P1, &[EIDOLON_OF_BLOSSOMS])
            .hand(P0, &[ABDUCTION])
            .library(P0, &[FOREST; 3])
            .library(P1, &[PLAINS; 3])
            .actions(&[
                ME.casts(ABDUCTION),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, EIDOLON_OF_BLOSSOMS),
                Resolve,
                Resolve,
                ME.controls(EIDOLON_OF_BLOSSOMS, 1),
                ME.has(Zone::Hand, FOREST, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];

// CR 601.2d
const LIVING_INFERNO_TEST: &[Scenario] =
    &[
        Scenario::new("Hydrosurge leaves the announced damage division intact")
            .interaction(&[HYDROSURGE, FERAL_KRUSHOK])
            .battlefield(P0, &[LIVING_INFERNO])
            .battlefield(P1, &[ISLAND, FERAL_KRUSHOK])
            .hand(P1, &[HYDROSURGE])
            .actions(&[
                ME.activates(LIVING_INFERNO, 0),
                ME.target_count(1),
                ME.targets(FERAL_KRUSHOK),
                THEM.casts(HYDROSURGE),
                THEM.targets(LIVING_INFERNO),
                Resolve,
                THEM.has(Zone::Graveyard, FERAL_KRUSHOK, 1),
                ME.has(Zone::Graveyard, LIVING_INFERNO, 1),
            ]),
    ];

// CR 201.5
const MOONMIST_TEST: &[Scenario] =
    &[
        Scenario::new("A second Moonmist turns the Inquisitors back without ending the exile")
            .interaction(&[AVACYNIAN_MISSIONARIES, REDWOOD_TREEFOLK])
            .battlefield(
                P0,
                &[AVACYNIAN_MISSIONARIES, FOREST, FOREST, FOREST, FOREST],
            )
            .hand(P0, &[MOONMIST, MOONMIST])
            .battlefield(P1, &[REDWOOD_TREEFOLK])
            .actions(&[
                ME.casts(MOONMIST),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, REDWOOD_TREEFOLK, 1),
                ME.casts(MOONMIST),
                Resolve,
                ME.controls(AVACYNIAN_MISSIONARIES, 1),
                THEM.has(Zone::Exile, REDWOOD_TREEFOLK, 1),
            ]),
    ];

// CR 603.10f
const BLOOD_TYRANT_TEST: &[Scenario] =
    &[
        Scenario::new("Blood Tyrant returns without counters when its temporary controller loses")
            .interaction(&[TURN_AGAINST, SUDDEN_SHOCK])
            .seats(3)
            .life(P0, 1)
            .battlefield(P2, &[BLOOD_TYRANT])
            .battlefield(P0, &[MOUNTAIN; 5])
            .hand(P0, &[TURN_AGAINST])
            .battlefield(P1, &[MOUNTAIN; 2])
            .hand(P1, &[SUDDEN_SHOCK])
            .library(P0, &[MOUNTAIN; 5])
            .library(P1, &[MOUNTAIN; 5])
            .library(P2, &[FOREST; 5])
            .actions(&[
                ME.casts(TURN_AGAINST),
                Resolve,
                ME.controls(BLOOD_TYRANT, 1),
                ME.passes(),
                THEM.casts(SUDDEN_SHOCK),
                THEM.targets_player(ME),
                stack(0),
                Player(P2).controls(BLOOD_TYRANT, 1),
                Player(P2).pt(BLOOD_TYRANT, 5, 5),
            ]),
    ];

// CR 800.4a
const CHAIN_LIGHTNING_TEST: &[Scenario] =
    &[
        Scenario::new("A lethal Chain Lightning removes the copy its victim just made")
            .seats(3)
            .battlefield(P0, &[MOUNTAIN])
            .hand(P0, &[CHAIN_LIGHTNING])
            .life(P1, 3)
            .battlefield(P1, &[MOUNTAIN; 2])
            .actions(&[
                ME.casts(CHAIN_LIGHTNING),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                THEM.yes(),
                THEM.targets_player(Player(P2)),
                stack(0),
                Player(P2).life(20),
                ME.has(Zone::Graveyard, CHAIN_LIGHTNING, 1),
            ]),
    ];

// CR 608.2n
const RESEARCH_THE_DEEP_TEST: &[Scenario] =
    &[
        Scenario::new("Winning the clash returns Research the Deep before Leyline can exile it")
            .interaction(&[LEYLINE_OF_THE_VOID])
            .battlefield(P0, &[ISLAND; 2])
            .battlefield(P1, &[LEYLINE_OF_THE_VOID])
            .hand(P0, &[RESEARCH_THE_DEEP])
            .library(P0, &[FOREST, RESEARCH_THE_DEEP, ISLAND])
            .library(P1, &[PLAINS; 3])
            .actions(&[
                ME.casts(RESEARCH_THE_DEEP),
                Resolve,
                ME.yes(),
                THEM.yes(),
                ME.has(Zone::Hand, FOREST, 1),
                ME.has(Zone::Hand, RESEARCH_THE_DEEP, 1),
                ME.has(Zone::Exile, RESEARCH_THE_DEEP, 0),
            ]),
    ];

// CR 110.1
const SAMURAI_OF_THE_PALE_CURTAIN_TEST: &[Scenario] =
    &[
        Scenario::new("The Samurai exiles a manifested instant after lethal combat damage")
            .interaction(&[SOUL_SUMMONS, SCENT_OF_NIGHTSHADE, BARBARIAN_HORDE])
            .hand(P0, &[SOUL_SUMMONS])
            .battlefield(P0, &[PLAINS, PLAINS, SAMURAI_OF_THE_PALE_CURTAIN])
            .library(P0, &[SCENT_OF_NIGHTSHADE, PLAINS, PLAINS, PLAINS])
            .library(P1, &[FOREST; 4])
            .battlefield(P1, &[BARBARIAN_HORDE])
            .actions(&[
                ME.casts(SOUL_SUMMONS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SCENT_OF_NIGHTSHADE),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, BARBARIAN_HORDE),
                advance_to(3, TurnStep::EndOfCombat),
                ME.has(Zone::Exile, SCENT_OF_NIGHTSHADE, 1),
            ]),
    ];

// CR 614.4
const BLIGHTSTEEL_COLOSSUS_TEST: &[Scenario] = &[Scenario::new(
    "A manifested Blightsteel Colossus dies without replacing the move to the graveyard",
)
.interaction(&[SOUL_SUMMONS, ALPINE_GRIZZLY])
.hand(P0, &[SOUL_SUMMONS])
.battlefield(P0, &[PLAINS, PLAINS])
.library(P0, &[BLIGHTSTEEL_COLOSSUS, PLAINS, PLAINS, PLAINS])
.library(P1, &[FOREST; 4])
.battlefield(P1, &[ALPINE_GRIZZLY])
.actions(&[
    ME.casts(SOUL_SUMMONS),
    Resolve,
    advance_to(2, TurnStep::BeginningOfCombat),
    THEM.passes(),
    THEM.done_attacking(),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BLIGHTSTEEL_COLOSSUS),
    THEM.chooses(DecisionKind::Blocker, ALPINE_GRIZZLY),
    advance_to(3, TurnStep::EndOfCombat),
    ME.has(Zone::Graveyard, BLIGHTSTEEL_COLOSSUS, 1),
])];

// CR 614.4
const NISSAS_CHOSEN_TEST: &[Scenario] = &[Scenario::new(
    "A manifested Nissa's Chosen dies without replacing the move to the graveyard",
)
.interaction(&[SOUL_SUMMONS, CARNAGE_TYRANT])
.hand(P0, &[SOUL_SUMMONS])
.battlefield(P0, &[PLAINS, PLAINS])
.library(P0, &[NISSAS_CHOSEN, PLAINS, PLAINS, PLAINS])
.library(P1, &[FOREST; 4])
.battlefield(P1, &[CARNAGE_TYRANT])
.actions(&[
    ME.casts(SOUL_SUMMONS),
    Resolve,
    advance_to(2, TurnStep::BeginningOfCombat),
    THEM.passes(),
    THEM.done_attacking(),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(NISSAS_CHOSEN),
    THEM.chooses(DecisionKind::Blocker, CARNAGE_TYRANT),
    advance_to(3, TurnStep::EndOfCombat),
    ME.has(Zone::Graveyard, NISSAS_CHOSEN, 1),
])];

// CR 800.4d
const JOURNEY_TO_NOWHERE_TEST: &[Scenario] =
    &[
        Scenario::new("Journey leaves the Boars in exile when Burn eliminates its controller")
            .seats(3)
            .interaction(&[DURKWOOD_BOARS, TURN_BURN])
            .life(P0, 1)
            .battlefield(P0, &[PLAINS; 2])
            .hand(P0, &[JOURNEY_TO_NOWHERE])
            .battlefield(P1, &[DURKWOOD_BOARS])
            .battlefield(P2, &[MOUNTAIN; 2])
            .hand(P2, &[TURN_BURN])
            .actions(&[
                ME.casts(JOURNEY_TO_NOWHERE),
                Resolve,
                Resolve,
                THEM.has(Zone::Exile, DURKWOOD_BOARS, 1),
                ME.passes(),
                Player(P2).casts_face(TURN_BURN, FaceIx::BACK),
                Player(P2).targets_player(ME),
                stack(0),
                THEM.has(Zone::Exile, DURKWOOD_BOARS, 1),
            ]),
    ];

// CR 616.1g
const CARBONIZE_TEST: &[Scenario] = &[Scenario::new("Spider Umbra saves the Envoy from Carbonize")
    .interaction(&[SPIDER_UMBRA, EXPEDITION_ENVOY])
    .battlefield(P0, &[FOREST, EXPEDITION_ENVOY])
    .hand(P0, &[SPIDER_UMBRA])
    .battlefield(P1, &[MOUNTAIN; 3])
    .hand(P1, &[CARBONIZE])
    .actions(&[
        ME.casts(SPIDER_UMBRA),
        Resolve,
        ME.passes(),
        THEM.casts(CARBONIZE),
        THEM.targets(EXPEDITION_ENVOY),
        ME.has(Zone::Graveyard, SPIDER_UMBRA, 1),
        ME.controls(EXPEDITION_ENVOY, 1),
    ])];

// CR 601.2g
const INVENTORS_FAIR_TEST: &[Scenario] =
    &[
        Scenario::new(
            "Inventors' Fair checks the artifact count before Ironworks consumes a Shard",
        )
        .interaction(&[POWERSTONE_SHARD, KRARK_CLAN_IRONWORKS])
        .battlefield(
            P0,
            &[
                INVENTORS_FAIR,
                KRARK_CLAN_IRONWORKS,
                POWERSTONE_SHARD,
                POWERSTONE_SHARD,
            ],
        )
        .library(P0, &[POWERSTONE_SHARD, FOREST])
        .actions(&[
            ME.activates(INVENTORS_FAIR, 2),
            ME.chooses(DecisionKind::PaymentPlan, POWERSTONE_SHARD),
            ME.chooses(DecisionKind::PaymentPlan, KRARK_CLAN_IRONWORKS),
            ME.picks(POWERSTONE_SHARD),
            ME.has(Zone::Graveyard, POWERSTONE_SHARD, 1),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.picks_up_to(POWERSTONE_SHARD),
            ME.has(Zone::Hand, POWERSTONE_SHARD, 1),
        ]),
    ];

// CR 201.5a
const GROTHAMA_TEST: &[Scenario] =
    &[
        Scenario::new("Humbling Grothama leaves only Sakashima's copy to fight an attacker")
            .interaction(&[SAKASHIMA_THE_IMPOSTOR, HUMBLE, ALPINE_GRIZZLY])
            .battlefield(
                P0,
                &[ISLAND, ISLAND, ISLAND, ISLAND, GROTHAMA_ALL_DEVOURING],
            )
            .hand(P0, &[SAKASHIMA_THE_IMPOSTOR])
            .library(P0, &[ISLAND; 3])
            .battlefield(P1, &[PLAINS, PLAINS, ALPINE_GRIZZLY])
            .hand(P1, &[HUMBLE])
            .library(P1, &[PLAINS; 3])
            .actions(&[
                ME.casts(SAKASHIMA_THE_IMPOSTOR),
                Resolve,
                ME.picks_up_to(GROTHAMA_ALL_DEVOURING),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(HUMBLE),
                THEM.targets(GROTHAMA_ALL_DEVOURING),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(ALPINE_GRIZZLY),
                stack(1),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Graveyard, ALPINE_GRIZZLY, 1),
                ME.has(Zone::Graveyard, GROTHAMA_ALL_DEVOURING, 0),
                ME.controls(SAKASHIMA_THE_IMPOSTOR, 1),
            ]),
    ];

// CR 201.5a
const LAZAV_TEST: &[Scenario] =
    &[
        Scenario::new("An attacker may fight the hexproof Lazav that has become Grothama")
            .interaction(&[GROTHAMA_ALL_DEVOURING, THOUGHT_SCOUR, ALPINE_GRIZZLY])
            .battlefield(P0, &[ISLAND, LAZAV_DIMIR_MASTERMIND])
            .hand(P0, &[THOUGHT_SCOUR])
            .library(P0, &[ISLAND; 3])
            .battlefield(P1, &[ALPINE_GRIZZLY])
            .library(P1, &[GROTHAMA_ALL_DEVOURING, PLAINS, PLAINS, PLAINS])
            .actions(&[
                ME.casts(THOUGHT_SCOUR),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(ALPINE_GRIZZLY),
                stack(1),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Graveyard, ALPINE_GRIZZLY, 1),
                ME.controls(LAZAV_DIMIR_MASTERMIND, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COLOSSAL_WHALE, COLOSSAL_WHALE_TEST),
    (EIDOLON_OF_BLOSSOMS, EIDOLON_OF_BLOSSOMS_TEST),
    (LIVING_INFERNO, LIVING_INFERNO_TEST),
    (MOONMIST, MOONMIST_TEST),
    (BLOOD_TYRANT, BLOOD_TYRANT_TEST),
    (CHAIN_LIGHTNING, CHAIN_LIGHTNING_TEST),
    (RESEARCH_THE_DEEP, RESEARCH_THE_DEEP_TEST),
    (
        SAMURAI_OF_THE_PALE_CURTAIN,
        SAMURAI_OF_THE_PALE_CURTAIN_TEST,
    ),
    (BLIGHTSTEEL_COLOSSUS, BLIGHTSTEEL_COLOSSUS_TEST),
    (NISSAS_CHOSEN, NISSAS_CHOSEN_TEST),
    (JOURNEY_TO_NOWHERE, JOURNEY_TO_NOWHERE_TEST),
    (CARBONIZE, CARBONIZE_TEST),
    (INVENTORS_FAIR, INVENTORS_FAIR_TEST),
    (GROTHAMA_ALL_DEVOURING, GROTHAMA_TEST),
    (LAZAV_DIMIR_MASTERMIND, LAZAV_TEST),
];

// Both reference engines return the creature even though the effect cannot see
// the phased-out source leave (CR 702.26b, 702.26k). XMage's GameImpl.leave sends
// a zone change for every owned permanent. Forge's GameAction.ceaseToExist runs
// leave-play commands for every object whose zone was the battlefield.
#[test]
fn phased_out_whale_leaves_its_prey_in_exile() {
    use crate::names::GALADRIELS_DISMISSAL;

    const PHASED_OUT: Scenario = WHALE
        .titled("A phased-out Whale leaves its prey in exile when its owner loses")
        .interaction(&[
            BLADE_OF_THE_SIXTH_PRIDE,
            GALADRIELS_DISMISSAL,
            PILLAR_OF_FLAME,
        ])
        .hand(P0, &[GALADRIELS_DISMISSAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COLOSSAL_WHALE),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
            ME.casts(GALADRIELS_DISMISSAL),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(COLOSSAL_WHALE, 0),
            THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
            Player(P2).casts(PILLAR_OF_FLAME),
            Player(P2).targets_player(ME),
            Resolve,
            THEM.controls(BLADE_OF_THE_SIXTH_PRIDE, 0),
            THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
        ]);
    vellum_scenario::plays_alike_in_both_layouts(&crate::CARDS, &PHASED_OUT).unwrap();
}
