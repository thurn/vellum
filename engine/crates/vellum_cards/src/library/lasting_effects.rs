//! How ongoing effects interact with later choices, copies and changes of zone.

use vellum_card::{
    Castings, Colors, DecisionKind, FaceIx, PlayerDesignation, Subtype, TurnStep, Zone,
};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names::{
    ABUNDANT_GROWTH, AJANI_NACATL_PARIAH, ARCANE_INFUSION, BLOOD_MOON, BROKKOS_APEX_OF_FOREVER,
    DARK_RITUAL, DWARVEN_PROVISIONER, FOREST, GEMRAZER, GLOWRIDER, GRAND_ABOLISHER, INKMOTH_NEXUS,
    INTANGIBLE_VIRTUE, ISLAND, KAMI_OF_ANCIENT_LAW, KOZILEK_THE_GREAT_DISTORTION,
    LIONS_EYE_DIAMOND, MINDSTAB, MISHRAS_FACTORY, MOUNTAIN, OCELOT_PRIDE, PLAINS, PRISMATIC_ENDING,
    REFLECTIONS_OF_LITTJARA, SIGILED_SKINK, SURGICAL_EXTRACTION, SWAMP, SWIFTWATER_CLIFFS,
    TEFERI_TIME_RAVELER, UGINS_LABYRINTH,
};
use crate::props;

const fn mutate(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

// Only X = 0 is affordable. The increase still contributes a second color (CR 601.2f).
const TAX: &[Scenario] =
    &[
        Scenario::new("Glowrider lets a zero-X Prismatic Ending exile a two-drop")
            .interaction(&[DWARVEN_PROVISIONER, PRISMATIC_ENDING])
            .battlefield(P0, &[GLOWRIDER, PLAINS, SWAMP])
            .battlefield(P1, &[DWARVEN_PROVISIONER])
            .hand(P0, &[PRISMATIC_ENDING])
            .actions(&[
                ME.casts(PRISMATIC_ENDING),
                ME.targets(DWARVEN_PROVISIONER),
                Resolve,
                THEM.has(Zone::Exile, DWARVEN_PROVISIONER, 1),
            ]),
    ];

const BROKKOS: &str = BROKKOS_APEX_OF_FOREVER;

// The copy keeps both the alternative cost and the target (CR 707.10).
const fn reflections(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BROKKOS, SIGILED_SKINK, INTANGIBLE_VIRTUE])
        .battlefield(
            P0,
            &[
                SIGILED_SKINK,
                INTANGIBLE_VIRTUE,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[REFLECTIONS_OF_LITTJARA, BROKKOS])
}

// Only the token gets Intangible Virtue's bonus (CR 731.2d).
const COPIED_MUTATION: &[Scenario] = &[
    reflections("A copied Brokkos on top makes the merged Skink a token").actions(&[
        ME.casts(REFLECTIONS_OF_LITTJARA),
        Resolve,
        ME.chooses_named("Beast"),
        mutate(BROKKOS),
        Resolve,
        stack(2),
        Resolve,
        ME.yes(),
        ME.controls(SIGILED_SKINK, 0),
        Resolve,
        ME.no(),
        ME.controls(BROKKOS, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BROKKOS),
        Resolve,
        ME.done_picking(),
        advance_to(1, TurnStep::End),
        THEM.life(13),
    ]),
    reflections("A copied Brokkos underneath leaves the Skink a nontoken").actions(&[
        ME.casts(REFLECTIONS_OF_LITTJARA),
        Resolve,
        ME.chooses_named("Beast"),
        mutate(BROKKOS),
        Resolve,
        stack(2),
        Resolve,
        ME.no(),
        ME.pt(SIGILED_SKINK, 2, 1),
        Resolve,
        ME.no(),
        ME.pt(SIGILED_SKINK, 2, 1),
        ME.controls(BROKKOS, 0),
    ]),
];

// The Aura grants its ability in layer 6, after Blood Moon changes the land type (CR 305.7).
const ENCHANTED_LAND: &[Scenario] =
    &[
        Scenario::new("A Mountain enchanted with Abundant Growth still produces black mana")
            .interaction(&[SWIFTWATER_CLIFFS, BLOOD_MOON, DARK_RITUAL])
            .battlefield(P0, &[FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[SWIFTWATER_CLIFFS])
            .hand(P1, &[DARK_RITUAL])
            .hand(P0, &[ABUNDANT_GROWTH, BLOOD_MOON])
            .library(P0, &[PLAINS; 4])
            .actions(&[
                ME.casts(ABUNDANT_GROWTH),
                ME.targets(SWIFTWATER_CLIFFS),
                Resolve,
                Resolve,
                ME.casts(BLOOD_MOON),
                Resolve,
                ME.passes(),
                THEM.has_subtype(SWIFTWATER_CLIFFS, Subtype::Mountain, true),
                THEM.casts(DARK_RITUAL),
                THEM.tapped(SWIFTWATER_CLIFFS, 1),
                THEM.has(Zone::Graveyard, DARK_RITUAL, 1),
            ]),
    ];

const SUSPEND: &[Scenario] =
    &[
        Scenario::new("Teferi lets Mindstab suspend during the opposing upkeep")
            .interaction(&[TEFERI_TIME_RAVELER])
            .battlefield(P0, &[TEFERI_TIME_RAVELER, SWAMP])
            .hand(P0, &[MINDSTAB])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[PLAINS; 4])
            .actions(&[
                ME.activates(TEFERI_TIME_RAVELER, 1),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.activates(MINDSTAB, 1),
                ME.has(Zone::Exile, MINDSTAB, 1),
                stack(0),
            ]),
    ];

// The opponent can pay for Surgical Extraction, but the mana ability leaves priority
// with the player who activated it (CR 117.3c and CR 605.3b).
const FLASHBACK: &[Scenario] =
    &[
        Scenario::new("The Diamond pays for flashback before Surgical Extraction can intervene")
            .interaction(&[LIONS_EYE_DIAMOND, SURGICAL_EXTRACTION])
            .battlefield(P0, &[LIONS_EYE_DIAMOND, ISLAND, ISLAND])
            .graveyard(P0, &[ARCANE_INFUSION])
            .library(P0, &[ISLAND; 4])
            .hand(P1, &[SURGICAL_EXTRACTION])
            .battlefield(P1, &[SWAMP])
            .actions(&[
                ME.activates(LIONS_EYE_DIAMOND, 0),
                ME.chooses_color(Colors::RED),
                stack(0),
                Action::Cast {
                    player: P0,
                    card: ARCANE_INFUSION,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.has(Zone::Graveyard, ARCANE_INFUSION, 0),
                Resolve,
                ME.has(Zone::Exile, ARCANE_INFUSION, 1),
                THEM.has(Zone::Hand, SURGICAL_EXTRACTION, 1),
            ]),
    ];

// The animation continues to affect the same permanent after it mutates (CR 731.2c).
const ANIMATION: &[Scenario] =
    &[
        Scenario::new("Gemrazer stays a 1/1 Blinkmoth until the Nexus animation expires")
            .interaction(&[GEMRAZER])
            .battlefield(P0, &[INKMOTH_NEXUS, FOREST, FOREST, FOREST, FOREST])
            .battlefield(P1, &[props::EQUIPMENT.card])
            .hand(P0, &[GEMRAZER])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.activates(INKMOTH_NEXUS, 1),
                Resolve,
                mutate(GEMRAZER),
                Resolve,
                ME.yes(),
                Resolve,
                THEM.has(Zone::Graveyard, props::EQUIPMENT.card, 1),
                ME.pt(GEMRAZER, 1, 1),
                ME.has_subtype(GEMRAZER, Subtype::Blinkmoth, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GEMRAZER),
                advance_to(2, TurnStep::Upkeep),
                THEM.player_counters(vellum_card::CounterKind::Poison, 1),
                ME.pt(GEMRAZER, 4, 4),
                ME.has_subtype(GEMRAZER, Subtype::Blinkmoth, false),
            ]),
    ];

const KOZILEK: &str = KOZILEK_THE_GREAT_DISTORTION;
const IMPRINT: &[Scenario] =
    &[
        Scenario::new("Removing Blood Moon lets the Labyrinth retrieve Kozilek")
            .interaction(&[KOZILEK, BLOOD_MOON, KAMI_OF_ANCIENT_LAW])
            .battlefield(P0, &[KAMI_OF_ANCIENT_LAW])
            .battlefield(P1, &[MOUNTAIN; 3])
            .hand(P0, &[UGINS_LABYRINTH, KOZILEK])
            .hand(P1, &[BLOOD_MOON])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.plays(UGINS_LABYRINTH),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, KOZILEK, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BLOOD_MOON),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_subtype(UGINS_LABYRINTH, Subtype::Mountain, true),
                ME.has(Zone::Exile, KOZILEK, 1),
                ME.activates(KAMI_OF_ANCIENT_LAW, 0),
                Resolve,
                ME.activates(UGINS_LABYRINTH, 2),
                Resolve,
                ME.has(Zone::Hand, KOZILEK, 1),
                ME.has(Zone::Exile, KOZILEK, 0),
            ]),
    ];

const PRIDE: &str = OCELOT_PRIDE;
const WARRIOR: &str = "Cat Warrior Token";
const CAT: &str = "Cat Token";

// Each trigger counts tokens when it reaches the copy instruction (CR 608.2h).
const CATS: &[Scenario] =
    &[
        Scenario::new("The second Ocelot Pride copies the first Pride's new tokens")
            .interaction(&[AJANI_NACATL_PARIAH])
            .battlefield(
                P0,
                &[
                    PRIDE, PRIDE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                ],
            )
            .hand(P0, &[AJANI_NACATL_PARIAH])
            .actions(&[
                ME.casts(AJANI_NACATL_PARIAH),
                Resolve,
                Resolve,
                ME.controls(WARRIOR, 1),
                ME.designation(PlayerDesignation::CitysBlessing, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PRIDE),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, PRIDE),
                Resolve,
                ME.controls(WARRIOR, 2),
                ME.controls(CAT, 2),
                Resolve,
                ME.controls(WARRIOR, 4),
                ME.controls(CAT, 6),
            ]),
    ];

// Grand Abolisher checks the land's current types after the animation applies (CR 613.11).
const RESTRICTION: &[Scenario] =
    &[
        Scenario::new("Grand Abolisher stops a second activation of the animated Nexus")
            .interaction(&[INKMOTH_NEXUS, MISHRAS_FACTORY])
            .battlefield(P0, &[GRAND_ABOLISHER])
            .battlefield(P1, &[INKMOTH_NEXUS, MISHRAS_FACTORY, ISLAND, ISLAND])
            .actions(&[
                THEM.can_activate(INKMOTH_NEXUS, true),
                THEM.activates(INKMOTH_NEXUS, 1),
                Resolve,
                ME.passes(),
                THEM.creature(INKMOTH_NEXUS, true),
                THEM.can_activate(INKMOTH_NEXUS, false),
                THEM.can_activate(MISHRAS_FACTORY, true),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GLOWRIDER, TAX),
    (REFLECTIONS_OF_LITTJARA, COPIED_MUTATION),
    (ABUNDANT_GROWTH, ENCHANTED_LAND),
    (MINDSTAB, SUSPEND),
    (ARCANE_INFUSION, FLASHBACK),
    (INKMOTH_NEXUS, ANIMATION),
    (UGINS_LABYRINTH, IMPRINT),
    (OCELOT_PRIDE, CATS),
    (GRAND_ABOLISHER, RESTRICTION),
];
